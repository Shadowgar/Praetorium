//! Bounded commander requests. All results are drafts, never accepted commitments.
use super::{Criterion, Draft, Step, goal::whole_number};

fn request(text: &str) -> &str {
    let text = text.trim().trim_end_matches(['.', '?', '!']);
    let lower = text.to_ascii_lowercase();
    let prefixes = [
        "please ",
        "can you ",
        "could you ",
        "i want to ",
        "i need to ",
    ];
    let start = prefixes
        .iter()
        .find(|p| lower.starts_with(**p))
        .map_or(0, |p| p.len());
    let rest = &lower[start..];
    let command = [
        "create an objective to ",
        "create a new objective to ",
        "set an objective to ",
        "create a mission to ",
        "make a mission to ",
        "create a goal to ",
        "set a goal to ",
    ]
    .iter()
    .find(|p| rest.starts_with(**p))
    .map_or(0, |p| p.len());
    &text[start + command..]
}

pub(crate) fn work_order(text: &str) -> Option<Draft> {
    if text.contains(['\r', '\n']) {
        return None;
    }
    let original = request(text);
    let line = original.to_ascii_lowercase();
    if let Some(draft) = biological_order(&line) {
        return Some(draft);
    }
    if matches!(
        line.as_str(),
        "create a mining mission"
            | "give me a mining mission"
            | "plan a mining mission"
            | "make me a mining mission"
            | "find me a mining mission"
            | "create a mining objective"
            | "create a mission for mining"
            | "i want a mining mission"
            | "i need a mining mission"
    ) {
        return Some(mining(text, None));
    }
    if let Some(item) = line
        .strip_prefix("mine ")
        .or_else(|| line.strip_prefix("create a mining mission for "))
    {
        if matches!(
            item,
            "platinum" | "painite" | "low temperature diamonds" | "tritium"
        ) {
            return Some(mining(text, Some(item)));
        }
    }
    let action = [
        "acquire and deliver ",
        "mine and deliver ",
        "buy and deliver ",
        "acquire ",
        "buy ",
        "mine ",
        "collect ",
        "obtain ",
        "deliver ",
    ]
    .into_iter()
    .find(|p| line.starts_with(p))?;
    let tail = &line[action.len()..];
    let digits = tail.find(|c: char| !c.is_ascii_digit() && c != ',')?;
    let tonnes = whole_number(&tail[..digits])?;
    if tonnes == 0 {
        return None;
    }
    let units = tail[digits..].trim_start();
    let cargo = ["tonnes of ", "tons of ", "tonnes ", "tons ", "t of ", "t "]
        .iter()
        .find_map(|p| units.strip_prefix(p))?;
    let separators = if action.ends_with("deliver ") {
        &[" to "][..]
    } else {
        &[
            " and deliver it to ",
            " and deliver them to ",
            " and deliver to ",
            " and take it to ",
        ][..]
    };
    let (item, place) = separators.iter().find_map(|sep| cargo.split_once(sep))?;
    let simple = |s: &str| {
        !s.trim().is_empty()
            && s.len() <= 72
            && s.chars()
                .all(|c| c.is_ascii_alphanumeric() || matches!(c, ' ' | '-' | '\''))
            && !s.split_whitespace().any(|w| {
                matches!(
                    w,
                    "and"
                        | "or"
                        | "then"
                        | "except"
                        | "without"
                        | "before"
                        | "after"
                        | "to"
                        | "from"
                        | "not"
                        | "instead"
                        | "but"
                        | "within"
                )
            })
    };
    if !simple(item)
        || !simple(place)
        || !item
            .chars()
            .all(|c| c.is_ascii_alphabetic() || c == ' ' || c == '-')
    {
        return None;
    }
    let place = &original[original.len() - place.len()..];
    let verb = if action == "deliver " {
        "Verify cargo"
    } else {
        action.split_whitespace().next()?
    };
    let evidence = "Report cumulative tonnes only after verifying delivery at the named destination. Cargo aboard or arrival alone cannot confirm delivery.";
    Some(Draft {
        title: format!("Deliver {tonnes} t of {item} to {place}"),
        description: text.into(),
        constraints: evidence.into(),
        criterion: Criterion::Manual(tonnes),
        steps: vec![
            Step {
                text: format!("{verb} - {tonnes} t of {item}"),
                milestone: false,
                done: false,
            },
            Step {
                text: format!("Verify delivery of {tonnes} t of {item} to {place}"),
                milestone: true,
                done: false,
            },
        ],
    })
}

fn mining(text: &str, item: Option<&str>) -> Draft {
    Draft {
        title: "Research a mining mission".into(),
        description: text.into(),
        constraints: item.map_or_else(
            || "Only mining".into(),
            |name| format!("Only mining. Mine commodity {name}"),
        ),
        criterion: Criterion::OngoingIncome,
        ..Default::default()
    }
}

fn biological_order(line: &str) -> Option<Draft> {
    let line = line.replace("two-hour", "2-hour").replace("one-hour", "1-hour");
    let mut constraints = String::from("Only exobiology");
    if let Some(duration) = line.strip_prefix("plan a ")
        .and_then(|s| s.strip_suffix(" exobiology expedition"))
    {
        let time = duration.strip_prefix("profitable ").unwrap_or(duration);
        let (number, unit) = time.split_once('-')?;
        let n = number.parse::<u32>().ok().filter(|n| *n > 0)?;
        let minutes = match unit {
            "hour" => n.checked_mul(60)?,
            "minute" => n,
            _ => return None,
        };
        constraints.push_str(&format!(". Within {minutes} minutes"));
    } else if !matches!(line.as_str(),
        "find the most profitable exobiology opportunities near me"
        | "find biological systems i have not completed"
        | "compare nearby biological opportunities"
        | "compare nearby exobiology opportunities"
        | "plan an exobiology expedition"
        | "maximize my credits per hour through exobiology"
        | "maximise my credits per hour through exobiology"
        | "find high-value biological species within my ship's practical travel range"
        | "find high-value biological species within my ship?s practical travel range"
    ) {
        return None;
    }
    Some(Draft {
        title: "Compare remaining biological opportunities".into(),
        description: "Maximize credits per hour through exobiology".into(),
        constraints,
        criterion: Criterion::OngoingIncome,
        ..Default::default()
    })
}

#[test]
fn biological_order_keeps_budget_and_domain() {
    use super::goal::{IncomeDomain, IncomeIntent};
    let draft = work_order("Plan a profitable two-hour exobiology expedition.").unwrap();
    draft.validate().unwrap();
    let intent = IncomeIntent::from_draft(&draft).unwrap();
    assert!(intent.allows(IncomeDomain::Exobiology));
    assert!(!intent.allows(IncomeDomain::Mining));
    assert!(intent.unresolved.is_empty());
    assert_eq!(intent.minutes, Some(120));
    assert!(work_order("Don't plan a profitable two-hour exobiology expedition").is_none());
}
