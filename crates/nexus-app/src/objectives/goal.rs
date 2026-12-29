pub(crate) use super::goal_work::work_order;
use super::{Criterion, Draft, MAX_TEXT, MAX_TITLE, validate_text};

// A reviewed purpose, separate from the journal measurement. Never infer
// research consent from the title of an existing manual or balance objective.
const LOCAL_INCOME: &str = "Compare income opportunities near my current location (no fixed radius)";

pub(crate) fn researches_income(draft: &Draft) -> bool {
    draft.criterion == Criterion::OngoingIncome
        || (matches!(draft.criterion, Criterion::CreditBalance(_)) && draft.description == LOCAL_INCOME)
}

/// A broad restatement inherits the commander's saved restrictions. A new
/// explicit restriction or a different balance target needs separate review.
pub(crate) fn same_income_goal(saved: &Draft, request: &Draft) -> bool {
    if saved.criterion != request.criterion && request.criterion != Criterion::OngoingIncome {
        return false;
    }
    let (Some(saved), Some(request)) = (IncomeIntent::from_draft(saved), IncomeIntent::from_draft(request)) else {
        return false;
    };
    if request == IncomeIntent::default() { return true; }
    // Compare the effective domains, independent of the order of exclusions.
    let mut left = saved;
    let mut right = request;
    if right.reported_system.is_none() { left.reported_system = None; }
    if !IncomeDomain::ALL.into_iter().all(|domain| left.allows(domain) == right.allows(domain)) {
        return false;
    }
    for intent in [&mut left, &mut right] {
        intent.excluded.clear();
        intent.required.clear();
    }
    left == right
}

fn income_balance(text: &str) -> Option<u64> {
    let (intent, request) = text.trim_end_matches('.').split_once('.')?;
    let intent = intent.trim().strip_suffix(" in this area")?;
    if !matches!(intent, "make as much money as possible" | "make an much money as possible"
        | "make as many credits as possible" | "maximize income" | "maximise income") {
        return None;
    }
    let amount = request.trim().strip_prefix("i want ")?;
    let number = amount.strip_suffix(" credits").or_else(|| amount.strip_suffix(" cr")).unwrap_or(amount);
    credit_number(number)
}

/// Read one explicit target, with optional free-text fields for intent.
pub(crate) fn interpret(input: &str) -> Result<Draft, String> {
    const TARGET_HELP: &str =
        "Enter one explicit target on the first line. Use the manual form for other goals.";
    validate_text(input, MAX_TITLE + 3 * MAX_TEXT, true)?;
    let mut lines = input.lines();
    let first = lines.next().unwrap_or_default().trim();
    let lower = first.to_ascii_lowercase();
    let mut draft = Draft::default();
    let mut seen_purpose = false;
    let mut seen_conditions = false;
    for line in lines.filter(|line| !line.trim().is_empty()) {
        let Some((label, value)) = line.split_once(':') else {
            return Err("Start each additional line with Purpose: or Conditions:.".into());
        };
        let (seen, field) = match label.trim().to_ascii_lowercase().as_str() {
            "purpose" => (&mut seen_purpose, &mut draft.description),
            "conditions" => (&mut seen_conditions, &mut draft.constraints),
            _ => return Err("Use Purpose: and Conditions: for additional details.".into()),
        };
        if *seen {
            return Err("Enter purpose and conditions once each.".into());
        }
        *seen = true;
        *field = value.strip_prefix(' ').unwrap_or(value).into();
    }
    if let Some(bounded) = work_order(first) {
        if seen_purpose || seen_conditions {
            return Err("Review additional conditions in the manual editor.".into());
        }
        bounded.validate()?;
        return Ok(bounded);
    }
    if let Some(balance) = income_balance(&lower) {
        if seen_purpose {
            return Err("Keep one income purpose and put restrictions under Conditions.".into());
        }
        draft.title = "Reach a credit balance through local income".into();
        draft.description = LOCAL_INCOME.into();
        draft.criterion = Criterion::CreditBalance(balance);
        draft.validate()?;
        return Ok(draft);
    }
    if nexus_ai::budget::TaskClass::has_income_signal(first) {
        draft.title = "Maximize ongoing income".into();
        draft.criterion = Criterion::OngoingIncome;
        draft.description = if seen_purpose {
            format!("{first}\n{}", draft.description)
        } else {
            first.into()
        };
        draft.validate()?;
        return Ok(draft);
    }

    let mut target = lower.as_str();
    if let Some((amount, _)) = lower.split_once(" through ") {
        let activity = &first[amount.len() + " through ".len()..];
        if seen_purpose || domain(activity).is_none() {
            return Err(
                "Put your activity on a separate Purpose: line and review the target.".into(),
            );
        }
        draft.description = activity.into();
        target = amount;
    }
    let target = target.strip_suffix('.').unwrap_or(target);
    if !target.starts_with("arrive in \"")
        && target.split(|ch: char| !ch.is_alphanumeric()).any(|word| {
            matches!(
                word,
                "more" | "another" | "extra" | "earn" | "since" | "additional" | "new" | "increase"
            )
        })
    {
        return Err("Tracking additional progress from a starting point is unavailable. Keep this goal as text until you can choose a measurement that matches it.".into());
    }
    let (title, criterion) = if let Some(amount) = target
        .strip_prefix("reach ")
        .and_then(|s| s.strip_suffix(" cr"))
    {
        (
            "Reach a credit balance",
            Criterion::CreditBalance(credit_number(amount).ok_or(TARGET_HELP)?),
        )
    } else if let Some(amount) = target
        .strip_prefix("fully survey ")
        .and_then(|s| s.strip_suffix(" systems total"))
    {
        (
            "Fully survey systems",
            Criterion::ScannedSystems(whole_number(amount).ok_or(TARGET_HELP)?),
        )
    } else if let Some(amount) = target
        .strip_prefix("reach ")
        .and_then(|s| s.strip_suffix(" cr in total exobiology sales"))
    {
        (
            "Redeem exobiology data",
            Criterion::ExobiologyEarnings(credit_number(amount).ok_or(TARGET_HELP)?),
        )
    } else if let Some(amount) = target
        .strip_prefix("report ")
        .and_then(|s| s.strip_suffix(" completed total"))
    {
        (
            "Report completion",
            Criterion::Manual(whole_number(amount).ok_or(TARGET_HELP)?),
        )
    } else if let Some(place) = target
        .strip_prefix("arrive in \"")
        .and_then(|s| s.strip_suffix('"'))
    {
        if place.trim().is_empty()
            || !place
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || matches!(b, b' ' | b'-' | b'\''))
        {
            return Err(TARGET_HELP.into());
        }
        let offset = "arrive in \"".len();
        (
            "Arrive in a system",
            Criterion::Destination(first[offset..offset + place.len()].into()),
        )
    } else {
        return Err(TARGET_HELP.into());
    };
    draft.title = title.into();
    draft.criterion = criterion;
    draft.validate()?;
    Ok(draft)
}

/// Parse whole numbers without rounding or silently accepting malformed groups.
pub(crate) fn whole_number(text: &str) -> Option<u64> {
    let text = text.trim();
    let mut groups = text.split(',');
    let first = groups.next()?;
    let digits = |part: &str| !part.is_empty() && part.bytes().all(|b| b.is_ascii_digit());
    if !digits(first)
        || (text.contains(',') && first.len() > 3)
        || !groups.all(|part| part.len() == 3 && digits(part))
    {
        return None;
    }
    text.replace(',', "").parse().ok()
}

pub(super) fn credit_number(text: &str) -> Option<u64> {
    for (suffix, scale) in [
        ("billion", 1_000_000_000),
        ("million", 1_000_000),
        ("b", 1_000_000_000),
        ("m", 1_000_000),
    ] {
        if let Some(number) = text.strip_suffix(suffix) {
            return whole_number(number)?.checked_mul(scale);
        }
    }
    whole_number(text)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Domain {
    Exploration,
    Exobiology,
    Both,
}

/// Recognize affirmative activities with an optional explicitly named area.
pub(super) fn domain(text: &str) -> Option<Domain> {
    if text.len() > MAX_TEXT {
        return None;
    }
    let lower = text.trim().trim_end_matches('.').to_ascii_lowercase();
    let text = lower.strip_prefix("through ").unwrap_or(&lower);
    let (activity, region) = text
        .split_once(" around ")
        .or_else(|| text.split_once(" near "))
        .or_else(|| text.split_once(" in "))
        .map_or((text, None), |(activity, place)| (activity, Some(place)));
    if let Some(place) = region
        && !named_area(place)
    {
        return None;
    }
    match activity {
        "exploration" | "explore" | "earn through exploration" | "earn credits through exploration" => Some(Domain::Exploration),
        "exobiology" | "do exobiology" | "earn through exobiology" | "earn credits through exobiology" => Some(Domain::Exobiology),
        "exploration and exobiology"
        | "exploration/exobiology"
        | "exobiology and exploration"
        | "explore and do exobiology"
        | "earn through exploration and exobiology"
        | "earn credits through exploration and exobiology" => Some(Domain::Both),
        _ => None,
    }
}

pub(super) fn named_area(place: &str) -> bool {
    !place.trim().is_empty()
        && place
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b' ' | b'-'))
        && !place.split_whitespace().any(|word| {
            matches!(
                word,
                "and"
                    | "or"
                    | "but"
                    | "not"
                    | "except"
                    | "without"
                    | "only"
                    | "avoid"
                    | "excluding"
                    | "unless"
                    | "never"
                    | "no"
                    | "before"
                    | "after"
            )
        })
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize)]
#[serde(rename_all = "snake_case")]
pub(crate) enum IncomeDomain {
    Trading,
    Mining,
    Exploration,
    Exobiology,
    Combat,
}

impl IncomeDomain {
    pub(crate) const ALL: [Self; 5] = [
        Self::Trading, Self::Mining, Self::Exploration, Self::Exobiology, Self::Combat,
    ];

    pub(crate) fn label(self) -> &'static str {
        match self {
            Self::Trading => "Trading",
            Self::Mining => "Mining",
            Self::Exploration => "Exploration",
            Self::Exobiology => "Exobiology",
            Self::Combat => "Combat",
        }
    }

    pub(crate) fn mentioned(self, phrase: &str) -> bool {
        phrase.split(|ch: char| !ch.is_alphabetic()).any(|word| match self {
            Self::Trading => matches!(word, "trade" | "trading" | "hauling"),
            Self::Mining => matches!(word, "mine" | "mining"),
            Self::Exploration => matches!(word, "explore" | "exploration" | "mapping"),
            Self::Exobiology => matches!(word, "exobiology" | "biology" | "sampling"),
            Self::Combat => matches!(word, "combat" | "bounties" | "bounty" | "fight" | "fighting"),
        })
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct IncomeIntent {
    pub(crate) mining_tonnes: Option<u64>,
    pub(crate) commodity: Option<String>,
    pub(crate) reported_system: Option<String>,
    pub(crate) stay_in: Option<String>,
    pub(crate) radius: Option<(u32, Option<String>)>,
    pub(crate) minutes: Option<u32>,
    pub(crate) destination: Option<String>,
    pub(crate) ship: Option<String>,
    pub(crate) budget: Option<u64>,
    pub(crate) preferences: Vec<String>,
    pub(crate) unresolved: Vec<String>,
    excluded: Vec<IncomeDomain>,
    required: Vec<IncomeDomain>,
}

impl IncomeIntent {
    pub(crate) fn from_draft(draft: &Draft) -> Option<Self> {
        if !researches_income(draft) {
            return None;
        }
        let mut intent = Self::default();
        for (text, conditions) in [(&draft.description, false), (&draft.constraints, true)] {
            let text = text.to_lowercase().replace('\u{2019}', "'");
            let normalized = text
                .replace(" and no ", "; no ")
                .replace(" and i have ", "; i have ")
                .replace(" and only ", "; only ")
                .replace(" but ", "; ");
            for clause in normalized.split([',', ';', '.', '\n']).map(str::trim) {
                if !clause.is_empty() {
                    intent.clause(clause, conditions);
                }
            }
        }
        Some(intent)
    }

    pub(crate) fn allows(&self, domain: IncomeDomain) -> bool {
        !self.excluded.contains(&domain)
            && (self.required.is_empty() || self.required.contains(&domain))
    }

    pub(crate) fn permits_target(&self, system: &str) -> bool {
        self.destination
            .as_ref()
            .is_none_or(|name| name.eq_ignore_ascii_case(system))
    }

    pub(crate) fn matches_ship(&self, ship: Option<&nexus_model::fleet::Ship>) -> bool {
        self.ship.as_ref().is_none_or(|name| {
            ship.is_some_and(|s| {
                name.eq_ignore_ascii_case(&s.ship_type)
                    || name.eq_ignore_ascii_case(&s.type_name)
                    || *name == s.id.to_string()
            })
        })
    }

    fn clause(&mut self, mut clause: &str, conditions: bool) {
        if let Some(rest) = clause.strip_prefix("i am in ").or_else(|| clause.strip_prefix("i'm in ")) {
            let (system, rest) = rest.split_once(" and ").unwrap_or((rest, ""));
            if named_area(system) {
                self.reported_system = Some(system.to_owned());
                clause = rest;
            }
        }
        if clause.is_empty() {
            return;
        }

        // Split attached clauses from the goal and from one another.
        let markers = [
            " destination ",
            " ship ",
            " budget ",
            " without ",
            " except ",
            " exclude ",
            " within ",
            " only ",
            " stay in ",
            " for at most ",
            " i have ",
            " prefer ",
            " prioritize ",
            " avoid ",
            " no ",
            " must ",
            " do not ",
            " don't ",
            " never ",
        ];
        // The "only" in this recognized prefix belongs to the restriction itself.
        let attached = clause.strip_prefix("use only ").unwrap_or(clause);
        if let Some(offset) = markers.iter().filter_map(|marker| attached.find(marker)).min() {
            let at = clause.len() - attached.len() + offset;
            let prefix = clause[..at].trim_end_matches(" and");
            self.clause(prefix, conditions);
            self.clause(clause[at..].trim(), true);
            return;
        }

        if conditions && let Some(n @ 1..=5000) = clause.strip_prefix("mine quantity ").and_then(|v| v.parse::<u64>().ok())
            && self.mining_tonnes.is_none() {
            self.mining_tonnes = Some(n);
            self.required.push(IncomeDomain::Mining);
            return;
        }
        if conditions && let Some(item) = clause.strip_prefix("mine commodity ")
            && matches!(item, "tritium" | "platinum" | "painite" | "low temperature diamonds" | "monazite")
            && self.commodity.is_none()
        {
            self.commodity = Some(item.into());
            self.required.push(IncomeDomain::Mining);
            return;
        }
        if let Some(amount) = clause
            .strip_prefix("budget ")
            .and_then(|v| credit_number(v.trim_end_matches(" cr")))
        {
            self.budget = Some(self.budget.map_or(amount, |old| old.min(amount)));
            return;
        }
        for (prefix, field) in [
            ("destination ", &mut self.destination),
            ("ship ", &mut self.ship),
        ] {
            if let Some(value) = clause.strip_prefix(prefix).filter(|v| named_area(v)) {
                if field.as_deref().is_some_and(|old| old != value) {
                    self.unresolved.push(clause.into());
                } else {
                    *field = Some(value.into());
                }
                return;
            }
        }
        if let Some(place) = clause.strip_prefix("stay in ").filter(|place| named_area(place)) {
            if self.stay_in.as_deref().is_some_and(|saved| saved != place) {
                self.unresolved.push(clause.into());
            } else {
                self.stay_in = Some(place.into());
            }
            return;
        }
        let limit = clause.strip_prefix("within ").or_else(|| clause.strip_prefix("i have "))
            .or_else(|| clause.strip_prefix("for at most ")).or_else(|| clause.strip_prefix("at most "));
        if let Some(limit) = limit {
            if let Some(minutes) = duration_minutes(limit) {
                self.minutes = Some(self.minutes.map_or(minutes, |saved| saved.min(minutes)));
                return;
            }
            if clause.starts_with("within ") && let Some(radius) = distance_limit(limit) {
                match &self.radius {
                    Some((_, anchor)) if anchor != &radius.1 => self.unresolved.push(clause.into()),
                    Some((old, _)) if *old <= radius.0 => (),
                    _ => self.radius = Some(radius),
                }
                return;
            }
        }
        if ["prefer ", "prioritize ", "prioritise ", "ideally "].iter().any(|prefix| clause.starts_with(prefix)) {
            self.preferences.push(clause.into());
            return;
        }
        for (prefixes, domains) in [
            (&["no ", "avoid ", "exclude ", "without ", "except ", "do not ", "don't ", "never "][..], &mut self.excluded),
            (&["only ", "use only "][..], &mut self.required),
        ] {
            if let Some(rest) = prefixes.iter().find_map(|prefix| clause.strip_prefix(prefix)) {
                let recognized: Vec<_> = rest.split(" or ").flat_map(|part| part.split(" and "))
                    .map(|part| IncomeDomain::ALL.into_iter().find(|domain| domain.mentioned(part)))
                    .collect();
                if recognized.iter().all(Option::is_some)
                    && rest.split_whitespace().all(|word| {
                        matches!(word, "and" | "or" | "do" | "doing" | "any" | "activities" | "activity")
                            || IncomeDomain::ALL.iter().any(|domain| domain.mentioned(word))
                    })
                {
                    domains.extend(recognized.into_iter().flatten());
                    return;
                }
                break;
            }
        }
        if conditions || clause.split_whitespace().any(|word| {
            matches!(word, "only" | "exclude" | "without" | "except" | "within" | "avoid" | "must" | "never" | "no" | "stay" | "don't")
        }) {
            self.unresolved.push(clause.into());
        }
    }
}

fn duration_minutes(text: &str) -> Option<u32> {
    let (amount, unit) = text.split_once(' ')?;
    let amount = amount.parse::<u32>().ok().filter(|amount| *amount > 0)?;
    match unit.trim() {
        "minute" | "minutes" | "min" => Some(amount),
        "hour" | "hours" | "hr" => amount.checked_mul(60),
        _ => None,
    }
}

fn distance_limit(text: &str) -> Option<(u32, Option<String>)> {
    let (amount, suffix) = text.split_once(' ')?;
    let ly = amount.parse::<u32>().ok().filter(|amount| (1..=1_000).contains(amount))?;
    let anchor = suffix.strip_prefix("ly of ").or_else(|| suffix.strip_prefix("light years of "));
    match anchor {
        Some("here" | "my current system") => Some((ly, None)),
        None if matches!(suffix, "ly" | "light years") => Some((ly, None)),
        Some(place) if named_area(place) => Some((ly, Some(place.into()))),
        _ => None,
    }
}

#[cfg(test)]
pub(crate) fn exploration_fortune_fixture() -> Draft {
    Draft {
        title: "Build my exploration fortune".into(),
        criterion: Criterion::CreditBalance(7_000_000_000),
        description: "Earn credits through exploration and exobiology around Colonia.".into(),
        constraints: "Avoid combat. Prioritize high-value biological discoveries. Sell biological data regularly.".into(),
        fitting: None,
        steps: vec![super::Step {
            text: "Check the equipment".into(),
            milestone: false,
            done: false,
        }],
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn use_only_restrictions_survive_attached_clause_splitting() {
        let mut goal = interpret("I am in Colonia and need to make the most money possible.").unwrap();
        goal.constraints = "Use only trading".into();
        let intent = IncomeIntent::from_draft(&goal).unwrap();
        assert!(intent.unresolved.is_empty());
        assert_eq!(IncomeDomain::ALL.into_iter().filter(|domain| intent.allows(*domain)).collect::<Vec<_>>(),
            [IncomeDomain::Trading]);

        goal.constraints = "Use only trading and exploration within 40 ly of Colonia".into();
        let intent = IncomeIntent::from_draft(&goal).unwrap();
        assert!(intent.unresolved.is_empty());
        assert_eq!(intent.radius, Some((40, Some("colonia".into()))));
        assert_eq!(IncomeDomain::ALL.into_iter().filter(|domain| intent.allows(*domain)).collect::<Vec<_>>(),
            [IncomeDomain::Trading, IncomeDomain::Exploration]);
    }

    #[test]
    fn income_negation_distinguishes_a_goal_from_activity_restrictions() {
        for text in [
            "Maximize income, do not do combat",
            "Maximize income and do not fight",
            "Earn as many credits as possible but don't do combat",
            "Do not do combat, maximize income",
            "Maximize income without combat",
            "Maximize my income, but exclude combat.",
            "Maximize income; never do combat",
        ] {
            let draft = interpret(text).unwrap_or_else(|error| panic!("{text}: {error}"));
            let intent = IncomeIntent::from_draft(&draft).unwrap();
            assert!(!intent.allows(IncomeDomain::Combat), "{text}");
            assert!(intent.allows(IncomeDomain::Trading), "{text}");
            assert!(intent.unresolved.is_empty(), "{text}: {:?}", intent.unresolved);
        }
        for text in [
            "Do not maximize income",
            "I don't want to make the most money possible",
            "I do not need to earn as many credits as possible",
            "Never maximize profit",
        ] {
            assert!(!nexus_ai::budget::TaskClass::is_income_objective(text), "{text}");
            assert!(interpret(text).is_err(), "{text}");
        }
    }

    #[test]
    fn objective_goal_text_preserves_intent_and_recognizes_explicit_targets() {
        let draft = interpret("Reach 7B Cr through exploration and exobiology around Colonia.\nConditions: Avoid combat, prioritize high-value biology, sell regularly").unwrap();
        assert_eq!(draft.criterion, Criterion::CreditBalance(7_000_000_000));
        assert_eq!(
            draft.description,
            "exploration and exobiology around Colonia."
        );
        assert_eq!(
            draft.constraints,
            "Avoid combat, prioritize high-value biology, sell regularly"
        );
        assert!(draft.steps.is_empty());

        for (goal, expected) in [
            (
                "Fully survey 50 systems total",
                Criterion::ScannedSystems(50),
            ),
            (
                "Reach 500M Cr in total exobiology sales",
                Criterion::ExobiologyEarnings(500_000_000),
            ),
            (
                "Arrive in \"Colonia\"",
                Criterion::Destination("Colonia".into()),
            ),
            ("Report 5 completed total", Criterion::Manual(5)),
        ] {
            let draft =
                interpret(&format!("{goal}\nPurpose: To practice and keep my notes.")).unwrap();
            assert_eq!(draft.criterion, expected);
            assert_eq!(draft.description, "To practice and keep my notes.");
        }
    }

    #[test]
    fn objective_goal_text_supports_ongoing_income_without_manual_parameters() {
        for text in [
            "I am in Colonia and need to make the most money possible.",
            "Earn as many credits as possible.",
            "What is the most profitable way to earn credits near my current system?",
        ] {
            let draft = interpret(text).unwrap();
            assert_eq!(draft.criterion, Criterion::OngoingIncome);
            let intent = IncomeIntent::from_draft(&draft).unwrap();
            assert_eq!(intent.minutes, None);
            assert_eq!(intent.radius, None);
            assert!(intent.unresolved.is_empty());
            assert!(IncomeDomain::ALL.into_iter().all(|domain| intent.allows(domain)));
            assert_eq!(nexus_ai::budget::TaskClass::classify(text), nexus_ai::budget::TaskClass::Planning);
        }
        let draft = interpret("I’m in Sol and want to maximize income without mining or combat within 25 ly of Sol. Prefer exobiology. I have 2 hours.").unwrap();
        let intent = IncomeIntent::from_draft(&draft).unwrap();
        assert_eq!(intent.reported_system.as_deref(), Some("sol"));
        assert_eq!(intent.radius, Some((25, Some("sol".into()))));
        assert_eq!(intent.minutes, Some(120));
        assert_eq!(intent.preferences, ["prefer exobiology"]);
        assert!(intent.unresolved.is_empty());
        assert!(!intent.allows(IncomeDomain::Combat));
        assert!(!intent.allows(IncomeDomain::Mining));
        assert!(intent.allows(IncomeDomain::Trading));
        assert!(intent.allows(IncomeDomain::Exobiology));

        let uncertain = interpret("Maximize profit without taking missions from my local faction\nConditions: stay in Sol; never pay fines").unwrap();
        let intent = IncomeIntent::from_draft(&uncertain).unwrap();
        assert_eq!(intent.stay_in.as_deref(), Some("sol"));
        assert_eq!(intent.unresolved.len(), 2);
    }

    #[test]
    fn objective_goal_text_requires_clarification_before_populating_targets() {
        for goal in [
            "Reach 7 or 8B Cr",
            "Reach about 7B Cr",
            "Reach 7,00,000 Cr",
            "Reach 7B Cr and report 5 completed total",
            "Reach 0 Cr",
            "Do not reach 7B Cr",
            "Reach 7B Cr through exploration without exobiology",
            "Reach 7B Cr\nPurpose: One\nPurpose: Two",
            "Fully survey 50 systems",
            "Arrive in Colonia and then Sol",
        ] {
            assert!(interpret(goal).is_err(), "{goal}");
        }
        assert!(
            interpret(&format!(
                "Reach 7B Cr\nConditions: {}",
                "é".repeat(MAX_TEXT)
            ))
            .is_err()
        );
        for goal in [
            "Earn another 500M Cr",
            "Reach 1M more Cr",
            "Fully survey 50 additional systems",
        ] {
            assert!(
                interpret(goal).unwrap_err().contains("starting point"),
                "{goal}"
            );
        }
        assert_eq!(
            domain(&exploration_fortune_fixture().description),
            Some(Domain::Both)
        );
        for purpose in [
            "Do not earn credits through exploration and exobiology around Colonia.",
            "Earn credits through exploration and exobiology around Colonia or elsewhere.",
            "Earn credits through exploration and exobiology around Colonia, but avoid exobiology.",
            "No exobiology",
            "Explore without exobiology",
            "Exploration or exobiology",
            "Exploration around Colonia but no exobiology",
            "Exploration and combat",
        ] {
            assert_eq!(domain(purpose), None, "{purpose}");
        }
    }
}

#[test]
fn repeated_income_respects_targets_and_unordered_activity_exclusions() {
    let saved = interpret("Maximize income without mining or combat.").unwrap();
    let again = interpret("Maximise income without combat or mining.").unwrap();
    assert!(same_income_goal(&saved, &again));
    let balance = interpret("Maximize income in this area. I want 7 billion").unwrap();
    assert!(same_income_goal(&balance, &interpret("Maximize income").unwrap()));
    assert!(!same_income_goal(&saved, &balance));
    assert!(!same_income_goal(&saved, &interpret("Maximize income within 20 ly").unwrap()));
}
