//! Application approval and session consent for each independent upload service.

use super::{Accounts, EdsmCredentials, InaraCredentials, UplinkConfig, secrets};
use nexus_uplink::{ServiceStatus, UplinkStatus};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Approval {
    OwnerHold,
    ProviderHold,
    Approved,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum UploadService {
    Eddn,
    Edsm,
    Inara,
    Edastro,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum UploadState {
    Isolated,
    Unavailable,
    AwaitingOwnerApproval,
    AwaitingApplicationApproval,
    Disabled,
    MissingCommander,
    MissingKey,
    UnreadableKey,
    AwaitingConsent,
    Paused,
    Ready,
    Connecting,
    Active,
    Failed,
}

// Per-release authorization, never read from preferences or the runtime environment.
fn qualified(token: Option<&str>) -> bool {
    !cfg!(debug_assertions) && token == Some(concat!("qualified-", env!("CARGO_PKG_VERSION")))
}

impl UploadService {
    pub(crate) const ALL: [Self; 4] = [Self::Eddn, Self::Edsm, Self::Inara, Self::Edastro];

    pub(crate) fn name(self) -> &'static str {
        match self {
            Self::Eddn => "EDDN",
            Self::Edsm => "EDSM",
            Self::Inara => "Inara",
            Self::Edastro => "EDAstro",
        }
    }

    pub(crate) fn approval(self) -> Approval {
        // Each service requires its own activation decision. Preferences cannot alter this policy.
        match self {
            Self::Eddn if qualified(option_env!("PRAETORIUM_EDDN_APPROVAL")) => Approval::Approved,
            Self::Edsm if qualified(option_env!("PRAETORIUM_EDSM_APPROVAL")) => Approval::Approved,
            Self::Edastro if qualified(option_env!("PRAETORIUM_EDASTRO_APPROVAL")) => Approval::Approved,
            Self::Eddn => Approval::OwnerHold,
            Self::Edsm => Approval::OwnerHold,
            Self::Inara => Approval::ProviderHold,
            Self::Edastro => Approval::OwnerHold,
        }
    }

    fn preferred(self, acc: &Accounts) -> bool {
        match self {
            Self::Eddn => acc.eddn_upload,
            Self::Edsm => acc.edsm_enabled,
            Self::Inara => acc.inara_enabled,
            Self::Edastro => acc.edastro_enabled,
        }
    }

    pub(crate) fn consent(self, acc: &mut Accounts) -> &mut bool {
        &mut acc.upload_consent[self as usize]
    }

    pub(crate) fn pause(self, acc: &mut Accounts) -> &mut bool {
        match self {
            Self::Eddn => &mut acc.eddn_paused,
            Self::Edsm => &mut acc.edsm_paused,
            Self::Inara => &mut acc.inara_paused,
            Self::Edastro => &mut acc.edastro_paused,
        }
    }

    pub(crate) fn configured(self, cfg: &UplinkConfig) -> Option<bool> {
        match self {
            Self::Eddn => cfg.eddn.then_some(cfg.eddn_paused),
            Self::Edsm => cfg.edsm_credentials().map(|_| cfg.edsm_paused),
            Self::Inara => cfg.inara_credentials().map(|_| cfg.inara_paused),
            Self::Edastro => cfg.edastro.then_some(cfg.edastro_paused),
        }
    }

    pub(crate) fn transport(self, status: &UplinkStatus) -> &ServiceStatus {
        match self {
            Self::Eddn => &status.eddn,
            Self::Edsm => &status.edsm,
            Self::Inara => &status.inara,
            Self::Edastro => &status.edastro,
        }
    }

    pub(super) fn state_with(
        self,
        acc: &Accounts,
        live: bool,
        isolated: bool,
        approval: Approval,
        status: &ServiceStatus,
    ) -> UploadState {
        if isolated {
            return UploadState::Isolated;
        }
        if !live {
            return UploadState::Unavailable;
        }
        match approval {
            Approval::OwnerHold => return UploadState::AwaitingOwnerApproval,
            Approval::ProviderHold => return UploadState::AwaitingApplicationApproval,
            Approval::Approved => {}
        }
        if !self.preferred(acc) {
            return UploadState::Disabled;
        }
        if self == Self::Edsm && acc.edsm_commander.trim().is_empty() {
            return UploadState::MissingCommander;
        }
        let key = match self {
            Self::Edsm => Some(acc.edsm_api_key.as_str()),
            Self::Inara => Some(acc.inara_api_key.as_str()),
            _ => None,
        };
        if let Some(key) = key {
            match secrets::status(key) {
                secrets::CredentialStatus::Missing => return UploadState::MissingKey,
                secrets::CredentialStatus::Unreadable => return UploadState::UnreadableKey,
                secrets::CredentialStatus::Readable(_) => {}
            }
        }
        if !acc.upload_consent[self as usize] {
            return UploadState::AwaitingConsent;
        }
        let paused = match self {
            Self::Eddn => acc.eddn_paused,
            Self::Edsm => acc.edsm_paused,
            Self::Inara => acc.inara_paused,
            Self::Edastro => acc.edastro_paused,
        };
        if paused {
            return UploadState::Paused;
        }
        if status.last_error.is_some() && !status.recovered {
            return UploadState::Failed;
        }
        if status.checking {
            return UploadState::Connecting;
        }
        if status.last_success.is_some() || status.account.is_some() {
            return UploadState::Active;
        }
        UploadState::Ready
    }

    pub(crate) fn state(
        self,
        acc: &Accounts,
        live: bool,
        isolated: bool,
        status: &ServiceStatus,
    ) -> UploadState {
        self.state_with(acc, live, isolated, self.approval(), status)
    }
}

pub(super) fn config_with(
    acc: &Accounts,
    approval: impl Fn(UploadService) -> Approval,
) -> UplinkConfig {
    let allowed = |service: UploadService| {
        approval(service) == Approval::Approved
            && service.preferred(acc)
            && acc.upload_consent[service as usize]
    };
    let inara = allowed(UploadService::Inara).then(|| InaraCredentials {
        api_key: secrets::open(&acc.inara_api_key),
    });
    let inara_profile_consent =
        inara.as_ref().is_some_and(|c| !c.api_key.trim().is_empty()) && acc.inara_profile_consent;
    UplinkConfig {
        software_name: crate::identity::NAME.to_owned(),
        software_version: env!("CARGO_PKG_VERSION").to_owned(),
        eddn: allowed(UploadService::Eddn),
        eddn_qualified: approval(UploadService::Eddn) == Approval::Approved,
        eddn_test_mode: acc.eddn_test_mode,
        eddn_paused: acc.eddn_paused,
        edsm: allowed(UploadService::Edsm).then(|| EdsmCredentials {
            commander_name: acc.edsm_commander.trim().to_owned(),
            journal_commander: acc.edsm_journal_commander.trim().to_owned(),
            api_key: secrets::open(&acc.edsm_api_key),
        }),
        edsm_paused: acc.edsm_paused,
        inara,
        inara_paused: acc.inara_paused,
        inara_profile_consent,
        edastro: allowed(UploadService::Edastro),
        edastro_paused: acc.edastro_paused,
    }
}
