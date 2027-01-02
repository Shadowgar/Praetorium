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
        if let Some(index) = item.find(|c: char| !c.is_ascii_digit() && c != ',')
            && let Some(n @ 1..=5000) = whole_number(&item[..index])
            && let Some(ore) = ["tonnes of ", "tons of ", "tonnes ", "tons ", "t of ", "t "]
                .iter().find_map(|prefix| item[index..].trim_start().strip_prefix(prefix))
            && matches!(ore, "platinum" | "painite" | "low temperature diamonds" | "tritium" | "monazite")
        {
            let mut draft = mining(text, Some(ore));
            draft.constraints.push_str(&format!(". Mine quantity {n}"));
            return Some(draft);
        }
        if matches!(
            item,
            "platinum" | "painite" | "low temperature diamonds" | "tritium" | "monazite"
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
        fitting: None,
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
    let compound=line.split_once(" in ").into_iter().chain(line.split_once(" within ")).min_by_key(|(g,_)|g.len());
    if let Some((goal,tail))=compound && matches!(goal,
        "plan an exobiology expedition"|"plan a profitable exobiology expedition"|
        "compare nearby biological opportunities"|"maximize exobiology earnings"|"maximise exobiology earnings"|
        "compare exobiology opportunities"|"find profitable biological systems") {
        let mut words=tail.split_whitespace().peekable();
        let (mut minutes,mut radius)=(None,None);
        while let Some(n)=words.next(){
            let value=match n {"one"=>1,"two"=>2,"three"=>3,n=>n.parse::<u32>().ok().filter(|n|*n>0)?};
            match words.next()? {
                "hour"|"hours" if minutes.is_none()=>minutes=Some(value.checked_mul(60)?),
                "minute"|"minutes" if minutes.is_none()=>minutes=Some(value),
                "ly" if radius.is_none()=>{
                    radius=Some(value);
                    if words.peek()==Some(&"of"){words.next();if words.next()!=Some("me"){return None;}}
                }
                _=>return None,
            }
            if words.peek().is_none(){break;}
            if words.peek()==Some(&"and"){words.next();}
            if !matches!(words.next(),Some("within"|"in")) || words.peek().is_none(){return None;}
        }
        if minutes.is_none() && radius.is_none(){return None;}
        if let Some(m)=minutes{constraints.push_str(&format!(". Within {m} minutes"));}
        if let Some(r)=radius{constraints.push_str(&format!(". Within {r} ly of my current system"));}
    } else if let Some(duration) = line.strip_prefix("plan a ")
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
    let compound=work_order("Plan an exobiology expedition within 90 minutes and within 35 ly").unwrap();
    let intent=IncomeIntent::from_draft(&compound).unwrap();
    let reverse=work_order("Plan an exobiology expedition within 35 ly of me and in 90 minutes").unwrap();
    assert_eq!(reverse.constraints,compound.constraints);
    assert!(work_order("Plan an exobiology expedition within 10 ly and within 25 ly").is_none());
    assert_eq!(intent.minutes,Some(90));
    assert_eq!(intent.radius,Some((35,None)));
    assert!(intent.unresolved.is_empty(),"{:?}",intent.unresolved);
    assert!(work_order("Plan an exobiology expedition within 90 minutes without fuel stops").is_none());
    assert!(work_order("Don't plan a profitable two-hour exobiology expedition").is_none());
}
