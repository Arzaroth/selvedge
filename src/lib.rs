//! What a self-updating desktop widget needs and its panel does not.
//!
//! Two projects shell out to a binary that draws a panel on three desktops,
//! and both have to answer the same question: how does a user who installed
//! this from a release archive get the next one, without the binary and the
//! QML it feeds ending up a release apart? That question has nothing to do
//! with either panel, and the answer was 1,400 lines long in both of them.
//!
//! Everything here is machinery. What differs between the two - the binary's
//! name, the repository its releases come from, the frontends it ships - is
//! declared by the caller in a [`Project`] and handed back in.
//!
//! [`plans`] is the other thing they share and is not about updating: adding
//! several subscriptions at one vendor up into one meter, which TokenGauge
//! and remuda both draw. [`brands`] is the third: each provider's mark and
//! colour, so the two draw a provider alike. [`usage`] is the fourth: the
//! records remuda writes and TokenGauge reads to tell which login spent what,
//! and the export TokenGauge prints for remuda's usage page. [`catalog`] is
//! what each subscription costs and weighs, and since when. [`accounts`] is
//! how a login's account id is derived, which remuda's store files it under
//! and TokenGauge matches the live login against.

pub mod accounts;
pub mod brands;
pub mod catalog;
pub mod frontend;
pub mod plans;
pub mod proc;
pub mod state;
#[cfg(feature = "updater")]
pub mod update;
pub mod usage;

pub use frontend::{Frontend, Restart, VersionSource};
pub use proc::which;
pub use state::UpdateStatus;

/// Everything the machinery cannot know about the project driving it.
///
/// A `&'static Project` is threaded through rather than read from a global,
/// so a test can describe a project that does not exist and drive the whole
/// install against it.
#[derive(Debug, Clone, Copy)]
pub struct Project {
    /// Every executable the release archive carries, the primary one first.
    /// That one also names the assets: `<primary>-<tag>-<target>.tar.gz`.
    ///
    /// A project shipping more than one names them all, because an update that
    /// replaced some of them would leave an install describing a version half
    /// of it is not. Declare the Windows spellings with the caller's own
    /// `cfg`: which names carry `.exe` is not something this crate can know.
    pub binaries: &'static [&'static str],
    /// `owner/repo` releases are pulled from.
    pub repo: &'static str,
    /// Environment variable that overrides `repo`, so a fork can update from
    /// its own releases without a rebuild.
    pub repo_env: &'static str,
    /// The running binary's version. It has to come from the caller:
    /// `CARGO_PKG_VERSION` here would be this crate's version, not theirs.
    pub version: &'static str,
    /// Desktop payloads shipped in the same archive as the binary.
    pub frontends: &'static [Frontend],
    /// Symlinks installed beside the binary, which an update has to keep
    /// pointing at the copy it just wrote.
    pub aliases: &'static [&'static str],
    /// Executables an older layout installed that nothing writes now. An
    /// update removes them rather than leaving a stale copy to answer.
    ///
    /// The opposite of an alias: an alias is an old name the binary still
    /// answers to, and gets a symlink.
    pub legacy: &'static [&'static str],
    /// How each platform is spelled in the release's asset names. The running
    /// one is looked up by OS and architecture, and its `name` must appear in
    /// exactly one asset.
    pub targets: &'static [Target],
    /// Windows: the registry key an MSI writes its ProductCode under, if this
    /// project ships one. `None` means every update replaces in place.
    ///
    /// Where MSI owns what is on disk, replacing the files underneath it
    /// leaves Windows describing a version that is no longer installed, and a
    /// later package comparing against it. So an install that came from the
    /// MSI is upgraded by the MSI.
    pub msi_marker_key: Option<&'static str>,
}

/// One platform as a release names it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Target {
    /// `std::env::consts::OS`.
    pub os: &'static str,
    /// `std::env::consts::ARCH`.
    pub arch: &'static str,
    /// The substring of the asset name that marks this platform's archive.
    pub name: &'static str,
}

/// `<os>-<arch>`, the spelling TailGauge and TokenGauge release under.
pub const SHORT_TARGETS: &[Target] = &[
    Target {
        os: "windows",
        arch: "x86_64",
        name: "windows-x86_64",
    },
    Target {
        os: "windows",
        arch: "aarch64",
        name: "windows-aarch64",
    },
    Target {
        os: "linux",
        arch: "x86_64",
        name: "linux-x86_64",
    },
    Target {
        os: "linux",
        arch: "aarch64",
        name: "linux-aarch64",
    },
    Target {
        os: "macos",
        arch: "x86_64",
        name: "macos-x86_64",
    },
    Target {
        os: "macos",
        arch: "aarch64",
        name: "macos-aarch64",
    },
];

impl Project {
    /// The executable the others are named after and the aliases point at.
    /// Without it in an archive there is nothing to update to.
    pub fn primary(&self) -> &'static str {
        self.binaries
            .first()
            .expect("a project ships at least one binary")
    }

    /// The repository to pull releases from, after the environment has had its
    /// say.
    pub fn repo(&self) -> String {
        std::env::var(self.repo_env).unwrap_or_else(|_| self.repo.to_string())
    }

    pub fn owner_and_name(&self) -> (String, String) {
        let repo = self.repo();
        match repo.split_once('/') {
            Some((owner, name)) => (owner.to_string(), name.to_string()),
            None => match self.repo.split_once('/') {
                Some((owner, name)) => (owner.to_string(), name.to_string()),
                None => (String::new(), repo),
            },
        }
    }
}

/// The environment is the process's, not a test's, so the tests that move it
/// take turns. Without this they pass alone and fail together, which reads as
/// flakiness rather than as two tests sharing one variable.
#[cfg(test)]
pub(crate) fn env_lock() -> std::sync::MutexGuard<'static, ()> {
    static LOCK: std::sync::Mutex<()> = std::sync::Mutex::new(());
    LOCK.lock().unwrap_or_else(|poisoned| poisoned.into_inner())
}

/// A project that does not exist, so the machinery can be driven without
/// standing up a real one. Its shape is the shape both real callers have.
#[cfg(test)]
pub(crate) const SAMPLE: Project = Project {
    binaries: &["samplegauge", "samplegauge-tui"],
    repo: "Arzaroth/SampleGauge",
    repo_env: "SAMPLEGAUGE_REPO",
    version: "1.2.3",
    frontends: SAMPLE_FRONTENDS,
    aliases: &["samplegauge-ctl", "samplegauge-watch"],
    legacy: &["samplegauge-update"],
    targets: SHORT_TARGETS,
    msi_marker_key: Some(r"HKCU\Software\SampleGauge"),
};

#[cfg(test)]
const SAMPLE_FRONTENDS: &[Frontend] = &[
    Frontend {
        id: "plasma",
        label: "KDE Plasma applet",
        payload: "plasma/org.samplegauge.plasmoid",
        artifact: "org.samplegauge.plasmoid",
        version_source: VersionSource::PlasmaMetadata,
        gsettings_schemas: false,
        compiled: false,
        restart: Restart::Cheap("kquitapp6 plasmashell && kstart plasmashell"),
    },
    Frontend {
        id: "gnome",
        label: "GNOME Shell extension",
        payload: "gnome/samplegauge@arzaroth.github.io",
        artifact: "samplegauge@arzaroth.github.io",
        version_source: VersionSource::GnomeMetadata,
        gsettings_schemas: true,
        compiled: true,
        restart: Restart::Session("log out and back in"),
    },
    Frontend {
        id: "omarchy",
        label: "Omarchy bar widget",
        payload: "omarchy/arzaroth.samplegauge",
        artifact: "arzaroth.samplegauge",
        version_source: VersionSource::ManifestVersion,
        gsettings_schemas: false,
        compiled: false,
        restart: Restart::Cheap("omarchy-shell -q shell rescanPlugins"),
    },
];

#[cfg(test)]
mod tests {
    use super::*;

    /// `repo_env` is what lets a fork update from its own releases, so its
    /// value comes from outside and can be anything. A value with no slash in
    /// it must not become a repository owner of `""`.
    #[test]
    fn a_malformed_repo_override_falls_back_to_the_one_built_in() {
        let _env = env_lock();
        // SAFETY: guarded above, and the variable is removed after.
        unsafe { std::env::set_var(SAMPLE.repo_env, "not-a-repo") };
        let (owner, name) = SAMPLE.owner_and_name();
        unsafe { std::env::remove_var(SAMPLE.repo_env) };

        assert_eq!(owner, "Arzaroth");
        assert_eq!(name, "SampleGauge");
    }

    #[test]
    fn a_well_formed_override_is_taken_whole() {
        let _env = env_lock();
        unsafe { std::env::set_var(SAMPLE.repo_env, "someone/Fork") };
        let (owner, name) = SAMPLE.owner_and_name();
        let repo = SAMPLE.repo();
        unsafe { std::env::remove_var(SAMPLE.repo_env) };

        assert_eq!((owner.as_str(), name.as_str()), ("someone", "Fork"));
        assert_eq!(repo, "someone/Fork");
    }

    #[test]
    fn the_primary_is_the_first_binary() {
        assert_eq!(SAMPLE.primary(), "samplegauge");
    }
}
