//! The browser launches a short-lived callback process. It relays only to the current user's
//! pending authorization, before app initialization or profile access.

use super::Error;
use super::http::{self, Callback, Pending};
use crate::mcp::win::{self, OwnerOnly, UserSid};
use std::ffi::{OsStr, OsString};
use std::os::windows::ffi::OsStrExt;
use std::os::windows::io::AsRawHandle;
use std::time::{Duration, Instant};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::windows::named_pipe::{ClientOptions, NamedPipeServer, ServerOptions};
use zeroize::Zeroizing;

const FLAG: &str = "--frontier-callback";
const HANDLER_KEY: &str = r"Software\Classes\praetorium";
const OWNER_MARKER: &str = "PraetoriumOAuthHandler";

fn name(user: &UserSid) -> String {
    format!(r"\\.\pipe\praetorium-frontier-{}", user.text)
}

pub(super) fn launch(args: &[OsString]) -> bool {
    // Extra arguments are refused in callback mode, including anything that looks like an app flag.
    if !args.iter().any(|arg| {
        arg == FLAG
            || arg.to_str().is_some_and(|s| {
                s.get(..11)
                    .is_some_and(|prefix| prefix.eq_ignore_ascii_case("praetorium:"))
            })
    }) {
        return false;
    }
    if let Err(reason) = deliver(args) {
        // This process exits before the application logger and profile are opened.
        if let Some(dir) = crate::settings::user_data_base() {
            let _ = std::fs::write(dir.join("Praetorium-frontier-callback.log"), reason);
        }
    }
    true
}

fn normalize(raw: &str) -> Option<std::borrow::Cow<'_, str>> {
    use std::borrow::Cow;
    let uri = match raw.strip_prefix("praetorium://auth/?") {
        Some(query) => Cow::Owned(format!("{}?{query}", http::CALLBACK)),
        None => Cow::Borrowed(raw),
    };
    http::callback_shape(&uri).then_some(uri)
}

fn deliver(args: &[OsString]) -> Result<(), &'static str> {
    let [flag, raw] = args else {
        return Err("Unexpected callback arguments");
    };
    if flag != FLAG {
        return Err("Missing callback argument flag");
    }
    let uri = raw
        .to_str()
        .and_then(normalize)
        .ok_or("Invalid callback URI shape")?;
    let rt = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .map_err(|_| "Could not initialize callback delivery")?;
    rt.block_on(async {
        let user = win::user_sid().ok_or("Could not identify the Windows user")?;
        tokio::time::timeout(
            Duration::from_secs(2),
            forward_to(&user, &name(&user), &uri),
        )
        .await
        .map_err(|_| "Callback delivery timed out")?
    })
}

async fn forward_to(user: &UserSid, endpoint: &str, raw: &str) -> Result<(), &'static str> {
    let mut pipe = ClientOptions::new()
        .security_qos_flags(win::SECURITY_IDENTIFICATION)
        .open(endpoint)
        .map_err(|_| "Could not open the callback pipe")?;
    if !win::owned_by(pipe.as_raw_handle(), user) {
        return Err("Could not verify the callback pipe owner");
    }
    pipe.write_u32(raw.len() as u32)
        .await
        .map_err(|_| "Could not write the callback frame length")?;
    pipe.write_all(raw.as_bytes())
        .await
        .map_err(|_| "Could not write the callback frame")
}

pub(super) async fn authorize(
    pending: &Pending,
    url: &reqwest::Url,
) -> Result<Zeroizing<String>, Error> {
    let mut pipe = listener()?;
    register()?;
    open_browser(url)?;
    tokio::time::timeout(http::AUTH_WINDOW, receive(&mut pipe, pending))
        .await
        .map_err(|_| Error::CallbackExpired)?
}

fn listener() -> Result<NamedPipeServer, Error> {
    let user = win::user_sid().ok_or(Error::CallbackDelivery)?;
    listener_at(&user, &name(&user))
}

fn listener_at(user: &UserSid, endpoint: &str) -> Result<NamedPipeServer, Error> {
    let owner = OwnerOnly::new(user).ok_or(Error::CallbackDelivery)?;
    let mut attrs = owner.attributes();
    // SAFETY: the descriptor and attributes are valid throughout the call and handles are not inherited.
    unsafe {
        ServerOptions::new()
            .first_pipe_instance(true)
            .reject_remote_clients(true)
            .max_instances(1)
            .create_with_security_attributes_raw(endpoint, (&raw mut attrs).cast())
            .map_err(|_| Error::CallbackDelivery)
    }
}

async fn receive(
    pipe: &mut NamedPipeServer,
    pending: &Pending,
) -> Result<Zeroizing<String>, Error> {
    loop {
        pipe.connect().await.map_err(|_| Error::CallbackDelivery)?;
        let raw = tokio::time::timeout(Duration::from_secs(1), read_callback(pipe)).await;
        let _ = pipe.disconnect();
        if let Ok(Some(raw)) = raw {
            match pending.callback(&raw, Instant::now()) {
                Callback::Code(code) => return Ok(code),
                Callback::Denied => return Err(Error::AuthorizationDenied),
                Callback::Ignore => {
                    tracing::warn!("Frontier callback did not match the pending authorization")
                }
            }
        } else {
            tracing::warn!("Frontier callback frame could not be read");
        }
    }
}

async fn read_callback(pipe: &mut NamedPipeServer) -> Option<Zeroizing<String>> {
    let len = pipe.read_u32().await.ok()? as usize;
    if !(1..=http::MAX_CALLBACK).contains(&len) {
        return None;
    }
    let mut body = Zeroizing::new(vec![0; len]);
    pipe.read_exact(&mut body).await.ok()?;
    Some(Zeroizing::new(std::str::from_utf8(&body).ok()?.to_owned()))
}

fn register() -> Result<(), Error> {
    use winreg::RegKey;
    use winreg::enums::{HKEY_CLASSES_ROOT, HKEY_CURRENT_USER, KEY_QUERY_VALUE, REG_SZ};
    let exe = std::env::current_exe().map_err(|_| Error::CallbackRegistration)?;
    let command = handler_command(exe.as_os_str()).ok_or(Error::CallbackRegistration)?;
    let hkcu = RegKey::predef(HKEY_CURRENT_USER);
    let hkcr = RegKey::predef(HKEY_CLASSES_ROOT);
    let existing = hkcr.open_subkey_with_flags("praetorium", KEY_QUERY_VALUE);
    match existing {
        Ok(key) if key.get_value::<u32, _>(OWNER_MARKER).ok() == Some(1) => {}
        Err(err) if err.kind() == std::io::ErrorKind::NotFound => {}
        _ => return Err(Error::CallbackRegistration),
    }
    let (key, _) = hkcu
        .create_subkey(HANDLER_KEY)
        .map_err(|_| Error::CallbackRegistration)?;
    key.set_value(OWNER_MARKER, &1u32)
        .map_err(|_| Error::CallbackRegistration)?;
    key.set_value("", &"URL:Praetorium Frontier authentication")
        .map_err(|_| Error::CallbackRegistration)?;
    let (shell, _) = key
        .create_subkey(r"shell\open\command")
        .map_err(|_| Error::CallbackRegistration)?;
    let raw = winreg::RegValue {
        bytes: wide(&command)
            .into_iter()
            .flat_map(u16::to_le_bytes)
            .collect(),
        vtype: REG_SZ,
    };
    shell
        .set_raw_value("", &raw)
        .map_err(|_| Error::CallbackRegistration)?;
    key.set_value("URL Protocol", &"")
        .map_err(|_| Error::CallbackRegistration)
}

fn handler_command(exe: &OsStr) -> Option<OsString> {
    if !std::path::Path::new(exe).is_absolute()
        || exe.encode_wide().any(|c| matches!(c, 0 | 34 | 37))
    {
        return None;
    }
    let mut command = OsString::from("\"");
    command.push(exe);
    command.push("\" --frontier-callback \"%1\"");
    Some(command)
}

fn wide(s: &OsStr) -> Vec<u16> {
    s.encode_wide().chain([0]).collect()
}

fn open_browser(url: &reqwest::Url) -> Result<(), Error> {
    use windows_sys::Win32::UI::Shell::ShellExecuteW;
    use windows_sys::Win32::UI::WindowsAndMessaging::SW_SHOWNORMAL;
    let open = wide(OsStr::new("open"));
    let address = Zeroizing::new(wide(OsStr::new(url.as_str())));
    // SAFETY: both strings are terminated UTF-16 and remain alive until ShellExecuteW returns.
    let result = unsafe {
        ShellExecuteW(
            std::ptr::null_mut(),
            open.as_ptr(),
            address.as_ptr(),
            std::ptr::null(),
            std::ptr::null(),
            SW_SHOWNORMAL,
        )
    };
    if result as isize > 32 {
        Ok(())
    } else {
        Err(Error::Browser)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn callback_process_can_only_forward_to_the_waiting_user_pipe() {
        let user = win::user_sid().unwrap();
        let endpoint = crate::mcp::test_endpoint("frontier");
        let mut server = listener_at(&user, &endpoint).unwrap();
        assert!(matches!(
            listener_at(&user, &endpoint),
            Err(Error::CallbackDelivery)
        ));
        let expected = "praetorium://auth?state=fixture&code=fixture";
        let task = async {
            let (received, sent) = tokio::join!(
                async {
                    server.connect().await.unwrap();
                    read_callback(&mut server).await
                },
                forward_to(&user, &endpoint, expected)
            );
            assert!(received.is_some_and(|raw| raw.as_str() == expected));
            assert_eq!(sent, Ok(()));
        };
        tokio::time::timeout(Duration::from_secs(2), task)
            .await
            .unwrap();
        drop(server);
        assert!(forward_to(&user, &endpoint, expected).await.is_err());
    }

    #[test]
    fn windows_callback_normalization_preserves_query_and_state_validation() {
        let pending = Pending::new().unwrap();
        let url = pending.url("https://auth.frontierstore.net").unwrap();
        let (_, state) = url.query_pairs().find(|(key, _)| key == "state").unwrap();
        let query = format!("code=synthetic%2Bvalue&state={state}");
        let canonical = format!("praetorium://auth?{query}");
        for uri in [canonical.clone(), format!("praetorium://auth/?{query}")] {
            let normalized = normalize(&uri).unwrap();
            assert!(normalized == canonical);
            assert!(
                matches!(pending.callback(&normalized, Instant::now()), Callback::Code(code) if code.as_str() == "synthetic+value")
            );
        }
        for uri in [
            format!("praetorium://auth//?{query}"),
            format!("praetorium://auth/other?{query}"),
            format!("praetorium://auth.evil/?{query}"),
        ] {
            assert!(normalize(&uri).is_none());
        }
        let wrong = normalize("praetorium://auth/?code=synthetic&state=wrong").unwrap();
        assert!(matches!(
            pending.callback(&wrong, Instant::now()),
            Callback::Ignore
        ));
    }

    #[test]
    fn quotes_the_executable_and_callback_argument() {
        let path = OsStr::new(r"C:\Long Directory\Praetorium.exe");
        assert_eq!(
            handler_command(path).unwrap(),
            r#""C:\Long Directory\Praetorium.exe" --frontier-callback "%1""#
        );
        assert!(handler_command(OsStr::new(r"C:\%ENV%\Praetorium.exe")).is_none());
    }
}
