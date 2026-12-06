use std::fs;
use std::path::{Path, PathBuf};

use anyhow::{Context, Result};

use super::default::default_config;
use super::model::{Config, CONFIG_VERSION};

#[derive(Debug, Clone)]
pub struct AppPaths {
    root: PathBuf,
}

impl AppPaths {
    pub fn from_root(root: PathBuf) -> Self {
        Self { root }
    }

    pub fn root(&self) -> &Path {
        &self.root
    }

    pub fn applied(&self) -> PathBuf {
        self.root.join("applied.json")
    }

    pub fn draft(&self) -> PathBuf {
        self.root.join("draft.json")
    }

    pub fn backups(&self) -> PathBuf {
        self.root.join("backups")
    }

    pub fn logs(&self) -> PathBuf {
        self.root.join("logs")
    }

    pub fn ensure(&self) -> Result<()> {
        fs::create_dir_all(&self.root)
            .with_context(|| format!("создать папку {}", self.root.display()))?;
        fs::create_dir_all(self.backups())
            .with_context(|| format!("создать папку {}", self.backups().display()))?;
        fs::create_dir_all(self.logs())
            .with_context(|| format!("создать папку {}", self.logs().display()))?;
        Ok(())
    }
}

#[derive(Debug, Clone)]
pub struct LoadedConfig {
    pub applied: Config,
    pub draft: Config,
}

#[derive(Debug, Clone)]
pub struct ConfigStore {
    paths: AppPaths,
}

impl ConfigStore {
    pub fn new(paths: AppPaths) -> Self {
        Self { paths }
    }

    pub fn paths(&self) -> &AppPaths {
        &self.paths
    }

    pub fn load(&self) -> Result<LoadedConfig> {
        self.paths.ensure()?;

        let applied_path = self.paths.applied();
        let applied = if applied_path.exists() {
            read_config(&applied_path)?
        } else {
            let config = default_config();
            write_config(&applied_path, &config)?;
            config
        };

        let draft_path = self.paths.draft();
        let draft = if draft_path.exists() {
            read_config(&draft_path)?
        } else {
            let config = applied.clone();
            write_config(&draft_path, &config)?;
            config
        };

        Ok(LoadedConfig { applied, draft })
    }

    /// Load the config, quarantining unreadable files instead of aborting startup.
    /// Returns the loaded config plus human-readable warnings for the UI.
    pub fn load_recovering(&self) -> (LoadedConfig, Vec<String>) {
        match self.load() {
            Ok(loaded) => (loaded, Vec::new()),
            Err(error) => {
                let mut warnings = vec![format!("Конфигурация повреждена: {error}")];
                let stamp = std::time::SystemTime::now()
                    .duration_since(std::time::UNIX_EPOCH)
                    .map(|duration| duration.as_secs())
                    .unwrap_or(0);

                for path in [self.paths.applied(), self.paths.draft()] {
                    if !path.exists() || read_config(&path).is_ok() {
                        continue;
                    }
                    let stem = path
                        .file_stem()
                        .map(|stem| stem.to_string_lossy().to_string())
                        .unwrap_or_else(|| "config".to_string());
                    let quarantine = path.with_file_name(format!("{stem}.corrupt-{stamp}.json"));
                    if std::fs::rename(&path, &quarantine).is_ok() {
                        warnings.push(format!(
                            "Повреждённый файл сохранён как {}",
                            quarantine.display()
                        ));
                    }
                }

                match self.load() {
                    Ok(loaded) => (loaded, warnings),
                    Err(retry_error) => {
                        warnings.push(format!(
                            "Не удалось восстановить конфигурацию: {retry_error}"
                        ));
                        let config = default_config();
                        let _ = self.commit(&config);
                        (
                            LoadedConfig {
                                applied: config.clone(),
                                draft: config,
                            },
                            warnings,
                        )
                    }
                }
            }
        }
    }

    pub fn save_draft(&self, config: &Config) -> Result<()> {
        self.paths.ensure()?;
        write_config(&self.paths.draft(), config)
    }

    pub fn commit(&self, config: &Config) -> Result<()> {
        self.paths.ensure()?;
        write_config(&self.paths.applied(), config)?;
        write_config(&self.paths.draft(), config)
    }
}

fn read_config(path: &Path) -> Result<Config> {
    let text = fs::read_to_string(path)
        .with_context(|| format!("прочитать {}", path.display()))?;
    let config: Config = serde_json::from_str(&text)
        .with_context(|| format!("разобрать JSON {}", path.display()))?;
    Ok(migrate(config))
}

fn migrate(mut config: Config) -> Config {
    if config.version == 0 {
        config.version = CONFIG_VERSION;
    }
    config
}

fn write_config(path: &Path, config: &Config) -> Result<()> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)
            .with_context(|| format!("создать папку {}", parent.display()))?;
    }

    let bytes = serde_json::to_vec_pretty(config).context("сериализовать конфиг")?;
    let tmp = path.with_extension("json.tmp");
    fs::write(&tmp, &bytes).with_context(|| format!("записать {}", tmp.display()))?;

    if path.exists() {
        fs::remove_file(path).with_context(|| format!("заменить {}", path.display()))?;
    }
    fs::rename(&tmp, path).with_context(|| format!("переименовать {}", path.display()))?;
    Ok(())
}
