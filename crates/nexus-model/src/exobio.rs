//! Exobiology sampling assistant and unsold Vista Genomics data.

use crate::location::surface_distance;
use nexus_data::exobio as xb;
use nexus_journal::events as ev;
use nexus_journal::Timestamp;

#[derive(Debug, Clone, Copy)]
pub struct SamplePoint {
    pub lat: f64,
    pub lon: f64,
    pub ts: Timestamp,
}

#[derive(Debug, Clone)]
pub struct SampleInProgress {
    pub genus: String,
    pub species: String,
    pub species_symbol: String,
    pub variant: Option<String>,
    pub system_address: u64,
    pub body_id: u32,
    pub body_name: String,
    /// Where each sample was taken (live only — the journal does not record positions).
    pub points: Vec<SamplePoint>,
    /// 1..=3 samples taken.
    pub stage: u8,
    pub started: Timestamp,
    /// Latest journal sampling event for this chain, even without a position.
    pub observed_at: Timestamp,
    pub colony_range_m: Option<u32>,
    pub value: Option<i64>,
}

fn valid_point((lat, lon): (f64, f64)) -> bool {
    lat.abs() <= 90.0 && lon.abs() <= 180.0
}

impl SampleInProgress {
    /// Only use surface telemetry from the body and session containing this chain.
    pub fn status<'a>(&self, gs: &'a crate::GameState) -> Option<&'a nexus_journal::companion::Status> {
        let loc = &gs.location;
        let st = gs.surface_status()?;
        if loc.system_address != self.system_address || loc.body_id != Some(self.body_id)
            || (!self.body_name.is_empty() && !self.body_name.eq_ignore_ascii_case(st.body_name.as_deref()?))
            || st.timestamp < self.observed_at
        { return None; }
        Some(st)
    }

    /// Distance to the nearest previous sample from `pos` on a body of `radius_m`.
    pub fn nearest_sample_m(&self, pos: (f64, f64), radius_m: f64) -> Option<f64> {
        if !radius_m.is_finite() || radius_m <= 0.0 || !valid_point(pos)
            || self.points.iter().any(|p| !valid_point((p.lat, p.lon))) { return None; }
        self.points.iter().map(|p| surface_distance((p.lat, p.lon), pos, radius_m))
            .reduce(f64::min).filter(|d| d.is_finite())
    }

    /// True when `pos` is far enough from every previous sample for the next one to count.
    pub fn far_enough(&self, pos: (f64, f64), radius_m: f64) -> Option<bool> {
        let range = f64::from(self.colony_range_m.filter(|r| *r > 0)?);
        if !(1..=2).contains(&self.stage) || self.points.len() != usize::from(self.stage) { return None; }
        Some(self.nearest_sample_m(pos, radius_m)? >= range)
    }
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct BioRecord {
    pub ts: Timestamp,
    pub genus: String,
    pub species: String,
    /// The species' codex symbol (`$Codex_Ent_Stratum_07_Name;`): the same in every game language, unlike `species`.
    pub species_symbol: String,
    pub variant: Option<String>,
    pub variant_symbol: Option<String>,
    pub system_address: u64,
    pub system: String,
    pub body_id: u32,
    pub body_name: String,
    pub value: i64,
    /// We expect the first-logged bonus (nobody had set foot on the body when we scanned it).
    pub bonus_expected: bool,
}

impl BioRecord {
    pub fn expected_payout(&self) -> i64 {
        self.value + if self.bonus_expected { self.value * xb::FIRST_LOGGED_BONUS_FACTOR } else { 0 }
    }
}

/// Validated itemized journal proceeds. The sale does not identify the source body.
#[derive(Debug, Clone)]
pub struct VistaReceipt {
    /// [predicted bonus absent/present][paid absent/present]. Only independently unique matches.
    pub bonus_outcomes: [[usize; 2]; 2],
    /// Sale amounts are authoritative even when no unique source body is known.
    pub ambiguous_rows: usize,
    pub unmatched_rows: usize,
    pub at: Timestamp,
    pub market_id: u64,
    pub total: i64,
    pub samples: std::sync::Arc<[ev::BioDataSale]>,
}

#[derive(Debug, Clone, Default)]
pub struct ExoBio {
    pub current: Option<SampleInProgress>,
    pub unsold: Vec<BioRecord>,
    pub sold_total: i64,
    pub analysed_total: u64,
    /// Listed at death. An incomplete prior sale may already have removed some in game.
    pub listed_at_death: usize,
    pub uncertain_at_death: usize,
    pub sales: Vec<(Timestamp, i64)>,
    pub receipts: Vec<VistaReceipt>,
    /// Sales the game logged without their samples (`SellOrganicData` with an empty `BioData`), since the list was last
    /// cleared and the last death. No journal says which samples they sold, or for how much.
    pub unlisted_sales: Vec<Timestamp>,
    /// Commander-specific display cutoff restored before journal replay. Older analyses
    /// remain eligible for sale matching. Clearing does not establish redemption.
    pub cleared: Option<Timestamp>,
    /// Hidden by Clear list, retained for reconciliation with later sales.
    #[doc(hidden)]
    pub cleared_unsold: Vec<BioRecord>,
    #[doc(hidden)]
    pub latest_analysis: std::collections::BTreeMap<(u64, u32, String, Option<String>), Timestamp>,
}

pub enum ScanOutcome {
    Ignored,
    Started,
    Progress(u8),
    Completed(BioRecord),
}

impl ExoBio {
    #[allow(clippy::too_many_arguments)]
    pub fn on_scan_organic(
        &mut self,
        o: &ev::ScanOrganic,
        ts: Timestamp,
        position: Option<(f64, f64)>,
        system: &str,
        body_name: &str,
        body_unfootfalled: bool,
    ) -> ScanOutcome {
        let genus = o.genus_localised.clone().unwrap_or_else(|| nexus_data::names::humanize_symbol(&o.genus));
        let species = o.species_localised.clone().unwrap_or_else(|| nexus_data::names::humanize_symbol(&o.species));
        let point = position.filter(|p| valid_point(*p)).map(|(lat, lon)| SamplePoint { lat, lon, ts });
        let same = self
            .current
            .as_ref()
            .is_some_and(|c| c.species_symbol == o.species && c.body_id == o.body && c.system_address == o.system_address);
        let stage = match o.scan_type.as_str() {
            "Log" => 1,
            "Sample" => 2,
            "Analyse" => 3,
            _ => return ScanOutcome::Ignored,
        };
        if self.current.as_ref().is_some_and(|c| ts < c.observed_at
            || (same && stage <= c.stage && (ts == c.observed_at || stage != 1))) {
            return ScanOutcome::Ignored;
        }
        // An overlapping journal segment can repeat the whole chain. Reject its
        // partial stages too, before they replace a newer sample in progress.
        let key = (o.system_address, o.body, o.species.clone(), o.variant.clone());
        if self.latest_analysis.get(&key).is_some_and(|previous| *previous >= ts) {
            return ScanOutcome::Ignored;
        }
        if stage == 3 {
            self.latest_analysis.insert(key, ts);
        }
        if stage == 1 || !same {
            self.current = Some(SampleInProgress {
                genus: genus.clone(),
                species: species.clone(),
                species_symbol: o.species.clone(),
                variant: o.variant_localised.clone().or_else(|| o.variant.clone()),
                system_address: o.system_address,
                body_id: o.body,
                body_name: body_name.to_string(),
                points: Vec::new(),
                stage: 0,
                started: ts,
                observed_at: ts,
                // By codex symbol first: the display names are in the game's language and the data's are English.
                colony_range_m: xb::colony_range_m(&o.genus)
                    .or_else(|| xb::colony_range_m(&genus))
                    .or_else(|| xb::colony_range_m(&o.species))
                    .or_else(|| xb::colony_range_m(&species)),
                value: xb::species(&o.species).or_else(|| xb::species(&species)).map(|s| s.value),
            });
        }
        let cur = self.current.as_mut().expect("set above");
        cur.stage = stage;
        cur.observed_at = cur.observed_at.max(ts);
        if let Some(p) = point {
            cur.points.push(p);
        }
        if stage < 3 {
            return if stage == 1 { ScanOutcome::Started } else { ScanOutcome::Progress(stage) };
        }
        let cur = self.current.take().expect("set above");
        self.analysed_total += 1;
        let rec = BioRecord {
            ts,
            genus: cur.genus,
            species: cur.species,
            species_symbol: cur.species_symbol,
            variant: cur.variant,
            variant_symbol: o.variant.clone(),
            system_address: o.system_address,
            system: system.to_string(),
            body_id: o.body,
            body_name: cur.body_name,
            value: cur.value.unwrap_or(0),
            bonus_expected: body_unfootfalled,
        };
        if self.before_clear(ts) {
            self.cleared_unsold.push(rec.clone());
        } else {
            self.unsold.push(rec.clone());
        }
        ScanOutcome::Completed(rec)
    }

    /// At or before the time the commander cleared the unsold list up to.
    fn before_clear(&self, ts: Timestamp) -> bool {
        self.cleared.is_some_and(|c| ts <= c)
    }

    /// Each sold sample takes one matching record off the unsold list. The match is on the species' codex symbol, which
    /// the game writes the same in every language. A recorded variant takes priority, then a matching bonus
    /// expectation and finally journal order. A sale has no body ID, so ambiguous matches remain estimates.
    ///
    /// The game sometimes logs a sale with no samples in it (an empty `BioData`; seen when a commander sold many pages
    /// of samples at once). That sale is remembered in [`Self::unlisted_sales`] and takes nothing off the list: nothing
    /// says which samples it sold.
    pub fn on_sell(&mut self, s: &ev::SellOrganicData, ts: Timestamp) -> i64 {
        if s.bio_data.is_empty() {
            if !self.before_clear(ts) {
                self.unlisted_sales.push(ts);
            }
            return 0;
        }
        let Some((total, cumulative)) = s.bio_data.iter().try_fold(0i64, |sum, b| {
            if b.value < 0 || b.bonus < 0 { return None; }
            sum.checked_add(b.value)?.checked_add(b.bonus)
        }).and_then(|sum| Some((sum, self.sold_total.checked_add(sum)?))) else {
            if !self.before_clear(ts) { self.unlisted_sales.push(ts); }
            return 0;
        };
        // Evaluate before removing any samples. The ordinary sale matcher uses the paid
        // bonus to break ties, so its choice cannot establish prediction accuracy.
        let mut bonus_outcomes = [[0; 2]; 2];
        for sold in &s.bio_data {
            if sold.species.is_empty() || sold.value == 0 { continue; }
            let mut candidates = self.unsold.iter().chain(&self.cleared_unsold)
                .filter(|r| match_rank(r, sold, ts).is_some());
            let Some(r) = candidates.next() else { continue };
            if candidates.next().is_some() || r.ts.is_zero() || r.ts >= ts
                || self.unlisted_sales.iter().any(|at| *at >= r.ts)
                || self.receipts.iter().any(|prior| prior.at >= r.ts && prior.ambiguous_rows > 0
                    && prior.samples.iter().any(|row| match_rank(r,row,prior.at).is_some()))
                || s.bio_data.iter().filter(|row| match_rank(r,row,ts).is_some()).count() != 1 { continue; }
            bonus_outcomes[usize::from(r.bonus_expected)][usize::from(sold.bonus > 0)] += 1;
        }
        let mut rows = s.bio_data.iter().collect::<Vec<_>>();
        rows.sort_by_key(|row| row.variant.as_deref().is_none_or(str::is_empty));
        let (mut ambiguous_rows, mut unmatched_rows) = (0, 0);
        for sold in rows {
            let possibilities = self.unsold.iter().chain(&self.cleared_unsold)
                .filter(|r| match_rank(r, sold, ts).is_some()).take(2).count();
            ambiguous_rows += usize::from(possibilities > 1);
            unmatched_rows += usize::from(possibilities == 0);
            match (matching(&self.unsold, sold, ts), matching(&self.cleared_unsold, sold, ts)) {
                (Some((i, visible)), Some((_, hidden))) if visible < hidden => { self.unsold.remove(i); }
                (_, Some((i, _))) => { self.cleared_unsold.remove(i); }
                (Some((i, _)), None) => { self.unsold.remove(i); }
                (None, None) => {}
            }
        }
        self.sold_total = cumulative;
        self.sales.push((ts, total));
        self.receipts.push(VistaReceipt {
            bonus_outcomes, ambiguous_rows, unmatched_rows,
            at: ts, market_id: s.market_id, total, samples: s.bio_data.as_slice().into(),
        });
        total
    }

    /// Arriving in another system abandons a partly sampled organism (the game discards it).
    pub fn on_system(&mut self, system_address: u64) {
        if self.current.as_ref().is_some_and(|c| c.system_address != system_address) {
            self.current = None;
        }
    }

    /// Unsold exobiology data is lost on death, and with it any doubt about what an unlisted sale took.
    pub fn on_death(&mut self) {
        self.listed_at_death += self.unsold.len();
        if let Some(last) = self.unlisted_sales.iter().max() {
            self.uncertain_at_death += self.unsold.iter().filter(|r| r.ts <= *last).count();
        }
        self.unsold.clear();
        self.cleared_unsold.clear();
        self.unlisted_sales.clear();
        self.current = None;
    }

    pub fn unsold_value(&self) -> i64 {
        self.unsold.iter().map(BioRecord::expected_payout).sum()
    }

    /// The sales the game logged without their samples that may have sold some of the samples listed: those after the
    /// oldest of them was analysed (a sale can't take a sample analysed after it). Oldest first.
    pub fn doubtful_sales(&self) -> impl Iterator<Item = Timestamp> + '_ {
        let oldest = self.unsold.iter().map(|r| r.ts).min();
        self.unlisted_sales.iter().copied().filter(move |t| oldest.is_some_and(|o| *t >= o))
    }

    /// Where Clear list clears the list up to: the newest of the samples listed and of the sales logged without their
    /// samples. None when there's nothing to clear.
    pub fn clear_point(&self) -> Option<Timestamp> {
        self.unsold.iter().map(|r| r.ts).chain(self.unlisted_sales.iter().copied()).max()
    }

    /// Clears the unsold list up to `upto` (from [`Self::clear_point`]): the samples analysed then or before leave it,
    /// and so do the sales logged without their samples. A sample analysed later stays. Never clears less than an
    /// earlier Clear did.
    pub fn clear(&mut self, upto: Timestamp) {
        if self.before_clear(upto) {
            return;
        }
        self.cleared = Some(upto);
        self.cleared_unsold.extend(self.unsold.extract_if(.., |r| r.ts <= upto));
        self.unlisted_sales.retain(|t| *t > upto);
    }
}

type SaleMatch = (bool, bool, Timestamp);

fn matching(unsold: &[BioRecord], sold: &ev::BioDataSale, at: Timestamp) -> Option<(usize, SaleMatch)> {
    unsold.iter().enumerate().filter_map(|(i, record)| Some((i, match_rank(record, sold, at)?))).min_by_key(|(_, rank)| *rank)
}

fn match_rank(record: &BioRecord, sold: &ev::BioDataSale, at: Timestamp) -> Option<SaleMatch> {
    let species_matches = if sold.species.is_empty() {
        sold.species_localised.as_deref().is_some_and(|name| record.species.eq_ignore_ascii_case(name))
    } else {
        record.species_symbol.eq_ignore_ascii_case(&sold.species)
    };
    if !species_matches || record.ts > at {
        return None;
    }
    let variant = sold.variant.as_deref().filter(|v| !v.is_empty());
    let exact_variant = match (variant, record.variant_symbol.as_deref()) {
        (Some(a), Some(b)) if a.eq_ignore_ascii_case(b) => true,
        (Some(_), Some(_)) => return None,
        _ => false,
    };
    Some((!exact_variant, record.bonus_expected != (sold.bonus > 0), record.ts))
}

#[cfg(test)]
mod tests {
    use super::*;

    const TECTONICAS: i64 = 19_010_800;

    /// A Stratum Tectonicas analysed on `body_id` at `ts`, with the first-logged bonus expected or not.
    fn tectonicas(body_id: u32, ts: i64, bonus_expected: bool) -> BioRecord {
        BioRecord {
            ts: Timestamp(ts),
            genus: "Stratum".into(),
            species: "Stratum Tectonicas".into(),
            species_symbol: "$Codex_Ent_Stratum_07_Name;".into(),
            variant: None,
            variant_symbol: None,
            system_address: 100,
            system: "Alpha".into(),
            body_id,
            body_name: format!("Alpha {body_id}"),
            value: TECTONICAS,
            bonus_expected,
        }
    }

    /// A sale of one Tectonicas, paid with the first-logged bonus or not; `symbol` false: a sale naming it only.
    fn sale(bonus: bool, symbol: bool) -> ev::SellOrganicData {
        let sold = ev::BioDataSale {
            species: if symbol { "$Codex_Ent_Stratum_07_Name;".into() } else { String::new() },
            species_localised: Some("Stratum Tectonicas".into()),
            value: TECTONICAS,
            bonus: if bonus { TECTONICAS * xb::FIRST_LOGGED_BONUS_FACTOR } else { 0 },
            ..Default::default()
        };
        ev::SellOrganicData { market_id: 1, bio_data: vec![sold] }
    }

    fn bodies(bio: &ExoBio) -> Vec<u32> {
        bio.unsold.iter().map(|r| r.body_id).collect()
    }

    /// A sale of some of a species' samples takes off the one its bonus agrees with. The first on the list expected no
    /// bonus; taking it for a sale that paid one left the other listed at five times what it will fetch.
    #[test]
    fn bonus_calibration_never_uses_payout_to_break_a_tie() {
        let mut bio = ExoBio { unsold: vec![tectonicas(2,10,false),tectonicas(3,20,true)], ..Default::default() };
        bio.on_sell(&sale(true,true),Timestamp(30));
        bio.on_sell(&sale(false,true),Timestamp(40));
        assert!(bio.receipts.iter().all(|r|r.bonus_outcomes==[[0;2];2]));
        bio.unsold.push(tectonicas(4,50,true));
        bio.on_sell(&sale(false,true),Timestamp(60));
        assert_eq!(bio.receipts[2].bonus_outcomes,[[0,0],[1,0]]);
    }

    #[test]
    fn ambiguous_receipts_and_listed_losses_are_separate_from_proceeds() {
        let mut bio = ExoBio { unsold: vec![tectonicas(2, 10, false), tectonicas(3, 20, true)], ..Default::default() };
        let paid = bio.on_sell(&sale(true, true), Timestamp(30));
        assert_eq!(bio.receipts[0].ambiguous_rows, 1);
        assert_eq!(bio.receipts[0].unmatched_rows, 0);
        bio.unlisted_sales.push(Timestamp(40));
        bio.on_death();
        assert_eq!((bio.listed_at_death, bio.uncertain_at_death), (1, 1));
        assert_eq!(bio.sold_total, paid);
        bio.on_sell(&sale(false, true), Timestamp(50));
        assert_eq!(bio.receipts[1].unmatched_rows, 1);
    }

    #[test]
    fn a_sale_takes_off_the_sample_its_bonus_agrees_with() {
        let list = |second_bonus: bool| ExoBio { unsold: vec![tectonicas(2, 10, false), tectonicas(3, 20, second_bonus)], ..Default::default() };
        for symbol in [true, false] {
            let mut bio = list(true);
            bio.on_sell(&sale(true, symbol), Timestamp(30));
            assert_eq!(bodies(&bio), [2], "paid the bonus: the sample that expected it (symbol {symbol})");
            assert_eq!(bio.unsold_value(), TECTONICAS);
            let mut bio = list(true);
            bio.on_sell(&sale(false, symbol), Timestamp(30));
            assert_eq!(bodies(&bio), [3], "no bonus: the sample that expected none (symbol {symbol})");
        }
        // No sample agrees with the sale: the first comes off, as before.
        let mut bio = list(false);
        bio.on_sell(&sale(true, true), Timestamp(30));
        assert_eq!(bodies(&bio), [3]);
    }

    #[test]
    fn a_sale_matches_variant_before_bonus_and_reconciles_cleared_samples() {
        let mut first = tectonicas(2, 10, false);
        first.variant_symbol = Some("Green".into());
        let mut second = tectonicas(3, 20, true);
        second.variant_symbol = Some("Gold".into());
        let mut bio = ExoBio { unsold: vec![first, second], ..Default::default() };
        bio.clear(Timestamp(10));
        let mut sold = sale(true, true);
        sold.bio_data[0].variant = Some("Green".into());
        assert_eq!(bio.on_sell(&sold, Timestamp(30)), TECTONICAS * 5);
        assert_eq!(bodies(&bio), [3]);
        assert!(bio.cleared_unsold.is_empty());
        assert_eq!(bio.on_sell(&ev::SellOrganicData::default(), Timestamp(31)), 0);
        assert_eq!(bio.sales, [(Timestamp(30), TECTONICAS * 5)]);
        assert_eq!(bio.receipts.len(), 1);
        let receipt = &bio.receipts[0];
        assert_eq!((receipt.market_id, receipt.total, receipt.at), (1, TECTONICAS * 5, Timestamp(30)));
        assert_eq!(receipt.samples[0].variant.as_deref(), Some("Green"));
        assert_eq!(receipt.samples[0].bonus, TECTONICAS * 4);
        assert_eq!(bio.doubtful_sales().collect::<Vec<_>>(), [Timestamp(31)]);
    }

    #[test]
    fn invalid_receipts_cannot_remove_samples_or_inflate_proceeds() {
        for amount in [-1, i64::MAX] {
            let mut bio = ExoBio { unsold: vec![tectonicas(2, 10, false)], ..Default::default() };
            let mut sold = sale(true, true);
            sold.bio_data[0].value = amount;
            assert_eq!(bio.on_sell(&sold, Timestamp(30)), 0);
            assert_eq!(bodies(&bio), [2]);
            assert!(bio.receipts.is_empty());
            assert_eq!(bio.doubtful_sales().count(), 1);
        }
    }

    #[test]
    fn sampling_distance_needs_a_complete_chain_and_confirmed_body() {
        let mut gs = crate::GameState::default();
        let mut event = ev::ScanOrganic { system_address: 42, body: 7, species: "Test".into(), scan_type: "Log".into(), ..Default::default() };
        let here = (0.0, 0.0);
        let far = (0.0, 1.0);
        gs.exobio.on_scan_organic(&event, Timestamp(10), Some(here), "A", "A 7", false);
        let sample = gs.exobio.current.as_mut().unwrap();
        assert_eq!(sample.far_enough(far, 100000.0), None);
        sample.colony_range_m = Some(100);
        assert_eq!(sample.far_enough(far, 100000.0), Some(true));
        assert_eq!(sample.far_enough(here, 100000.0), Some(false));
        assert_eq!(sample.far_enough(far, f64::NAN), None);
        event.scan_type = "Sample".into();
        gs.exobio.on_scan_organic(&event, Timestamp(12), None, "A", "A 7", false);
        assert!(matches!(gs.exobio.on_scan_organic(&event, Timestamp(12), Some(here), "A", "A 7", false), ScanOutcome::Ignored));
        let sample = gs.exobio.current.as_ref().unwrap();
        assert_eq!(sample.far_enough(far, 100000.0), None);
        gs.location.system_address = 42;
        gs.location.body_id = Some(7);
        gs.location.body = Some("A 7".into());
        gs.status = Some(nexus_journal::companion::Status { timestamp: Timestamp(13), body_name: gs.location.body.clone(),
            latitude: Some(0.0), longitude: Some(1.0), planet_radius: Some(100000.0), ..Default::default() }.into());
        assert!(sample.status(&gs).is_none());
        gs.journal_arrival_in_session = true;
        assert!(sample.status(&gs).is_some());
        gs.location.body_id = Some(8);
        assert!(sample.status(&gs).is_none());
    }

    #[test]
    fn unknown_scan_stages_and_duplicate_analyses_do_not_create_samples() {
        let mut bio = ExoBio::default();
        let mut event = ev::ScanOrganic {
            system_address: 100, body: 2, species: "$Codex_Ent_Stratum_07_Name;".into(), scan_type: "Unknown".into(), ..Default::default()
        };
        assert!(matches!(bio.on_scan_organic(&event, Timestamp(10), None, "Alpha", "Alpha 2", false), ScanOutcome::Ignored));
        event.scan_type = "Analyse".into();
        assert!(matches!(bio.on_scan_organic(&event, Timestamp(20), None, "Alpha", "Alpha 2", false), ScanOutcome::Completed(_)));
        assert!(matches!(bio.on_scan_organic(&event, Timestamp(20), None, "Alpha", "Alpha 2", false), ScanOutcome::Ignored));
        assert_eq!(bio.analysed_total, 1);
        assert_eq!(bio.unsold[0].value, TECTONICAS);
    }
}
