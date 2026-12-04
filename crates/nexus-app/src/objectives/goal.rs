use super::{Criterion, Draft, MAX_TEXT, MAX_TITLE, validate_text};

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

fn credit_number(text: &str) -> Option<u64> {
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

#[cfg(test)]
pub(crate) fn exploration_fortune_fixture() -> Draft {
    Draft {
        title: "Build my exploration fortune".into(),
        criterion: Criterion::CreditBalance(7_000_000_000),
        description: "Earn credits through exploration and exobiology around Colonia.".into(),
        constraints: "Avoid combat. Prioritize high-value biological discoveries. Sell biological data regularly.".into(),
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
