//! Ship build export links (EDSY, Coriolis): the build as a journal `Loadout` event, compact JSON,
//! gzipped, URL-safe base64 with `=` escaped as `%3D` — the format both sites (and EDMC) use.

use base64::Engine;
use serde_json::Value;
use std::io::{Read, Write};

/// The build as a journal `Loadout` event, the one form both sites import from a link. EDSY tells a
/// build by its `"event":"Loadout"` (or by a whole SLEF export's header), and Coriolis's SLEF
/// export has no event: its build alone made EDSY say "Unrecognized JSON format". A SLEF export,
/// whole or one item, gives its build. `None` for text that isn't a JSON object.
fn loadout_event(json: &str) -> Option<Value> {
    let mut v: Value = serde_json::from_str(json).ok()?;
    if let Value::Array(items) = v {
        v = items.into_iter().find(Value::is_object)?;
    }
    if let Some(data) = v.get("data").filter(|d| d.is_object()) {
        v = data.clone();
    }
    v.as_object_mut()?.insert("event".into(), Value::from("Loadout"));
    Some(v)
}

fn encode_loadout(loadout: &str) -> Option<String> {
    let compact = serde_json::to_string(&loadout_event(loadout)?).ok()?;
    let mut gz = flate2::write::GzEncoder::new(Vec::new(), flate2::Compression::best());
    gz.write_all(compact.as_bytes()).ok()?;
    let bytes = gz.finish().ok()?;
    Some(base64::engine::general_purpose::URL_SAFE.encode(bytes).replace('=', "%3D"))
}

/// An edsy.org link that imports the build: a journal `Loadout` line, a SLEF export or its build.
pub fn edsy_url(loadout: &str) -> Option<String> {
    encode_loadout(loadout).map(|d| format!("https://edsy.org/#/I={d}"))
}

/// A coriolis.io link that imports the build, from the same kinds of text as [`edsy_url`].
pub fn coriolis_url(loadout: &str) -> Option<String> {
    encode_loadout(loadout).map(|d| format!("https://coriolis.io/import?data={d}"))
}

/// The build as a SLEF export (EDSY and Coriolis both import it): one item with Elite Nexus's header and the build's
/// `Loadout` as its data.
pub fn slef(loadout: &str) -> Option<String> {
    let data = loadout_event(loadout)?;
    let header = serde_json::json!({ "appName": crate::identity::NAME, "appVersion": env!("CARGO_PKG_VERSION"), "appURL": crate::identity::REPOSITORY });
    serde_json::to_string(&serde_json::json!([{ "header": header, "data": data }])).ok()
}

/// Maximum accepted size of the pasted or inflated build JSON.
pub const MAX_BUILD_TEXT: usize = 1024 * 1024;
const MAX_COMPRESSED: usize = 256 * 1024;
// Allow for URL-escaped padding and the surrounding URL.
const MAX_LINK: usize = MAX_COMPRESSED.div_ceil(3) * 4 + 1024;
const BAD_COMPRESSION: &str = "The build link contains an invalid or incomplete compressed build. Copy the complete link or export it as SLEF.";

/// The build JSON inside an EDSY or Coriolis *import* link (`edsy.org/#/I=…`,
/// `coriolis.io/import?data=…`, beta sites too), as EDMC, EDDiscovery and Elite Nexus write them.
/// The sites' own share links (`edsy.org/#/L=…`, `coriolis.io/outfit/…?code=…`) are coded with
/// their module tables and can't be read here.
pub fn decode_link(link: &str) -> Result<Option<String>, &'static str> {
    if link.len() > MAX_LINK {
        return Err("The build link is too large. Export one build as SLEF instead.");
    }
    let Ok(url) = reqwest::Url::parse(link) else { return Ok(None) };
    if !matches!(url.scheme(), "http" | "https") {
        return Ok(None);
    }
    let data = match url.host_str() {
        Some(host) if host == "edsy.org" || host.ends_with(".edsy.org") => {
            url.fragment().and_then(|fragment| fragment.strip_prefix("/I="))
        }
        Some(host) if host == "coriolis.io" || host.ends_with(".coriolis.io") => {
            if url.path().trim_end_matches('/') == "/import" {
                url.query().and_then(|query| query.split('&').find_map(|part| part.strip_prefix("data=")))
            } else {
                url.path().strip_prefix("/import/")
            }
        }
        _ => None,
    };
    let Some(data) = data else { return Ok(None) };
    let data = data.split('&').next().unwrap_or_default().replace("%3D", "=").replace("%3d", "=");
    let encoded = data.trim_end_matches('=');
    if encoded.len() > MAX_COMPRESSED * 4 / 3 + 1 {
        return Err("The compressed build is too large. Export one build as SLEF instead.");
    }
    use base64::engine::general_purpose::{STANDARD, STANDARD_NO_PAD, URL_SAFE, URL_SAFE_NO_PAD};
    let bytes = [&URL_SAFE, &URL_SAFE_NO_PAD, &STANDARD, &STANDARD_NO_PAD].into_iter().find_map(|engine| engine.decode(&data).ok())
        .ok_or("The build link has invalid encoding. Copy the complete link or export it as SLEF.")?;
    if bytes.len() > MAX_COMPRESSED {
        return Err("The compressed build is too large. Export one build as SLEF instead.");
    }
    let decoded = decompress_build(&bytes)?;
    String::from_utf8(decoded).map(Some).map_err(|_| "The build link does not contain UTF-8 text. Export it as SLEF instead.")
}

fn decompress_build(bytes: &[u8]) -> Result<Vec<u8>, &'static str> {
    const TOO_LARGE: &str = "The decoded build exceeds 1 MiB. Export one build as SLEF instead.";
    let mut decoded = Vec::new();
    if bytes.starts_with(&[0x1f, 0x8b]) {
        let decoder = flate2::bufread::GzDecoder::new(bytes);
        let mut bounded = decoder.take((MAX_BUILD_TEXT + 1) as u64);
        bounded.read_to_end(&mut decoded).map_err(|_| BAD_COMPRESSION)?;
        if decoded.len() > MAX_BUILD_TEXT {
            return Err(TOO_LARGE);
        }
        if !bounded.into_inner().into_inner().is_empty() {
            return Err(BAD_COMPRESSION);
        }
    } else {
        // Check StreamEnd explicitly. A truncated zlib stream can otherwise look like EOF.
        let mut decoder = flate2::Decompress::new(true);
        let mut chunk = [0; 8192];
        loop {
            let (input, output) = (decoder.total_in() as usize, decoder.total_out() as usize);
            let room = chunk.len().min(MAX_BUILD_TEXT + 1 - output);
            let status = decoder.decompress(&bytes[input..], &mut chunk[..room], flate2::FlushDecompress::None).map_err(|_| BAD_COMPRESSION)?;
            let (used, written) = (decoder.total_in() as usize, decoder.total_out() as usize - output);
            if output + written > MAX_BUILD_TEXT {
                return Err(TOO_LARGE);
            }
            decoded.extend_from_slice(&chunk[..written]);
            if status == flate2::Status::StreamEnd {
                if used != bytes.len() {
                    return Err(BAD_COMPRESSION);
                }
                break;
            }
            if used == input && written == 0 {
                return Err(BAD_COMPRESSION);
            }
        }
    }
    if decoded.is_empty() {
        return Err(BAD_COMPRESSION);
    }
    Ok(decoded)
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;

    /// EDSY's test for a build it can import (`importData` in edsy.js, read 2026-11-05): a SLEF
    /// export whose first item has `header.appName` and `data.Ship`, or journal events, of which it
    /// takes the `Loadout`s. Anything else is "Unrecognized JSON format".
    fn edsy_imports(v: &Value) -> bool {
        let first = v.get(0).unwrap_or(v);
        let slef = v.is_array() && first.pointer("/header/appName").is_some_and(|a| a.as_str().is_some_and(|s| !s.is_empty())) && first.pointer("/data/Ship").is_some();
        slef || first.get("event").and_then(Value::as_str) == Some("Loadout") && first.get("Ship").is_some_and(Value::is_string) && first.get("Modules").is_some_and(Value::is_array)
    }

    /// Coriolis's (`_importBuild` in Coriolis.jsx, read 2026-11-05): one SLEF item's `data`, a
    /// Frontier API ship (`modules`) or a journal `Loadout` (`Modules`).
    fn coriolis_imports(v: &Value) -> bool {
        let slef = v.get(0).and_then(|i| i.get("data")).is_some();
        slef || v.get("modules").is_some() || v.get("Modules").is_some_and(Value::is_array)
    }

    /// The JSON an import link carries.
    pub(crate) fn link_json(url: &str) -> Value {
        serde_json::from_str(&decode_link(url).expect("valid link").expect("decodes")).expect("JSON")
    }

    /// Both sites import the build behind both links.
    pub(crate) fn both_sites_import(build: &str) -> Value {
        let (edsy, coriolis) = (edsy_url(build).expect("EDSY link"), coriolis_url(build).expect("Coriolis link"));
        assert!(edsy.starts_with("https://edsy.org/#/I=H4sI") && coriolis.starts_with("https://coriolis.io/import?data=H4sI"));
        let json = link_json(&edsy);
        assert!(edsy_imports(&json), "EDSY can't import {json}");
        assert!(coriolis_imports(&link_json(&coriolis)), "Coriolis can't import {json}");
        json
    }

    #[test]
    fn roundtrip() {
        let line = r#"{ "timestamp":"2026-09-05T00:13:39Z", "event":"Loadout", "Ship":"empire_courier", "ShipID":17, "Modules":[] }"#;
        let url = edsy_url(line).unwrap();
        let data = url.strip_prefix("https://edsy.org/#/I=").unwrap().replace("%3D", "=");
        let gz = base64::engine::general_purpose::URL_SAFE.decode(data).unwrap();
        let mut s = String::new();
        flate2::read::GzDecoder::new(&gz[..]).read_to_string(&mut s).unwrap();
        assert!(s.contains("\"Ship\":\"empire_courier\""));
        assert!(coriolis_url(line).unwrap().starts_with("https://coriolis.io/import?data="));
        // A journal line goes as it is, compact.
        assert_eq!(both_sites_import(line), serde_json::from_str::<Value>(line).unwrap());
    }

    /// Elite Nexus's own SLEF export: EDSY takes it as SLEF, Coriolis by its first item's data, and Where to buy and
    /// the planner read it back.
    #[test]
    fn its_own_slef_export_goes_everywhere() {
        let journal = r#"{"event":"Loadout","Ship":"python","Modules":[{"Slot":"FrameShiftDrive","Item":"int_hyperdrive_size5_class5","On":true,"Priority":0}]}"#;
        let text = slef(journal).expect("slef");
        let v: Value = serde_json::from_str(&text).expect("json");
        assert!(edsy_imports(&v) && coriolis_imports(&v), "{text}");
        assert_eq!(v[0]["header"]["appName"], "Praetorium");
        assert_eq!(v[0]["header"]["appURL"], crate::identity::REPOSITORY);
        let back = crate::shopping::parse_build(&text).expect("read back");
        assert_eq!((back.ship.as_str(), back.modules.len()), ("python", 1));
        both_sites_import(&text);
    }

    /// Finding 15 of the 2026-11-04 play-test: a build pasted from Coriolis's SLEF export opened
    /// in EDSY as "Import failed: Unrecognized JSON format / No builds found".
    #[test]
    fn a_coriolis_slef_build_opens_in_edsy() {
        let slef = r#"[{"header":{"appName":"Coriolis","appVersion":"4.0","appURL":"https://coriolis.io/outfit/anaconda"},"data":{"Ship":"Anaconda","Modules":[
            {"Slot":"Armour","Item":"anaconda_armour_grade2","On":true,"Priority":1},
            {"Slot":"FrameShiftDrive","Item":"int_hyperdrive_size6_class5","On":true,"Priority":1,"Engineering":{"BlueprintName":"FSD_LongRange","Level":4,"Quality":0,"ExperimentalEffect":"special_fsd_heavy"}}]}}]"#;
        let data = serde_json::from_str::<Value>(slef).unwrap()[0]["data"].to_string();
        // What Where to buy keeps of a pasted SLEF is its build, which has no event.
        assert!(!edsy_imports(&serde_json::from_str(&data).unwrap()), "the failing case");
        for build in [data.as_str(), slef] {
            let json = both_sites_import(build);
            assert_eq!((json["event"].as_str(), json["Ship"].as_str()), (Some("Loadout"), Some("Anaconda")));
            assert_eq!(json["Modules"][1]["Engineering"]["BlueprintName"], "FSD_LongRange", "engineering goes along");
        }
        assert_eq!(edsy_url("not JSON"), None);
        assert_eq!(coriolis_url("[1, 2]"), None);
    }

    #[test]
    fn phase01dd_compressed_build_limits_and_errors() {
        use flate2::{Compression, write::{GzEncoder, ZlibEncoder}};
        let link = |bytes: &[u8]| format!("https://coriolis.io/import?data={}", base64::engine::general_purpose::URL_SAFE_NO_PAD.encode(bytes));
        for (size, over) in [(MAX_BUILD_TEXT, false), (MAX_BUILD_TEXT + 1, true)] {
            let text = vec![b' '; size];
            let mut gz = GzEncoder::new(Vec::new(), Compression::fast());
            gz.write_all(&text).unwrap();
            let mut zlib = ZlibEncoder::new(Vec::new(), Compression::fast());
            zlib.write_all(&text).unwrap();
            for bytes in [gz.finish().unwrap(), zlib.finish().unwrap()] {
                let decoded = decode_link(&link(&bytes));
                if over {
                    assert!(decoded.unwrap_err().contains("1 MiB"));
                } else {
                    assert_eq!(decoded.unwrap().unwrap().len(), size);
                    assert_eq!(decode_link(&link(&bytes[..bytes.len() - 2])), Err(BAD_COMPRESSION));
                    let mut extra = bytes;
                    extra.extend_from_slice(b"junk");
                    assert_eq!(decode_link(&link(&extra)), Err(BAD_COMPRESSION));
                }
            }
        }
        assert!(decode_link(&link(&vec![0; MAX_COMPRESSED])).unwrap_err().contains("invalid"));
        assert!(decode_link(&link(&vec![0; MAX_COMPRESSED + 1])).unwrap_err().contains("too large"));
        assert!(decode_link("https://edsy.org/#/I=***").unwrap_err().contains("encoding"));
        assert_eq!(decode_link("https://example.test/edsy.org/#/I=***"), Ok(None));
        assert!(decode_link(&"x".repeat(MAX_LINK + 1)).unwrap_err().contains("too large"));
    }

    #[test]
    fn import_links_decode() {
        let line = r#"{"event":"Loadout","Ship":"anaconda","Modules":[{"Slot":"FrameShiftDrive","Item":"int_hyperdrive_size6_class5"}]}"#;
        for url in [edsy_url(line).unwrap(), coriolis_url(line).unwrap(), coriolis_url(line).unwrap().replace("coriolis.io", "beta.coriolis.io")] {
            let json = decode_link(&url).expect("valid link").expect("decodes");
            assert!(json.contains("int_hyperdrive_size6_class5"), "{url}");
        }
        // The example link in docs/research/websites.md §2.1 (EDMC's encoding).
        let edmc = "https://edsy.org/#/I=H4sIABarzGoC_yXLwQqCQBSF4Xc56wnGWbSYtQRCUWCrIkSaG15QR2auhonv3lhwVufnW3Dybmwpwt4XFEIdLLiXqpkHCi7wRFXkD5nq2dYxGiice1gJIylcAvvAMsNqhbL1kuwh1B2VDb8k3zDWR0oNDylFdvTm3lHA_yty2EyBJuo3evS186OkKNxRlLrblNFmv8v0LjNXre1vN6xfxamCobgAAAA%3D";
        assert!(decode_link(edmc).unwrap().is_some_and(|j| j.contains("Loadout")));
        // Share links need the sites' own tables; other text isn't a link.
        assert_eq!(decode_link("https://coriolis.io/outfit/anaconda?code=A0p0tdFfldddsdf5"), Ok(None));
        assert_eq!(decode_link("https://edsy.org/#/L=Aw18ZlAB"), Ok(None));
        assert_eq!(decode_link("{\"event\":\"Loadout\"}"), Ok(None));
    }
}
