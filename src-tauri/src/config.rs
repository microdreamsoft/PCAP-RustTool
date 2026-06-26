use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AppConfig {
    #[serde(rename = "TShark_Path", default)]
    pub tshark_path: Option<String>,
    #[serde(rename = "Http_Decoders", default)]
    pub http_decoders: Option<String>,
}

impl Default for AppConfig {
    fn default() -> Self {
        Self {
            tshark_path: None,
            http_decoders: None,
        }
    }
}

pub fn roaming_config_path() -> Option<PathBuf> {
    dirs::config_dir().map(|d| d.join("pcap-analyzer").join("config.json"))
}

pub fn exe_adjacent_config_path() -> Option<PathBuf> {
    std::env::current_exe().ok().map(|p| {
        p.parent()
            .unwrap_or_else(|| Path::new("."))
            .join("config.json")
    })
}

fn load_file_config(path: &Path) -> Option<AppConfig> {
    if path.exists() {
        let content = std::fs::read_to_string(path).ok()?;
        serde_json::from_str::<AppConfig>(&content).ok()
    } else {
        None
    }
}

/// Config loading priority (last wins):
///   1. Hardcoded defaults
///   2. config.json in the same directory as the executable
///   3. config.json in the roaming config dir (%APPDATA%/pcap-analyzer/)
///   4. Environment variables (PCAP_TSHARK_PATH, PCAP_HTTP_DECODERS)
///   5. CLI arguments (--tshark-path/-t, --http-decoders/-d)
pub fn load_config(config_path_override: Option<&str>) -> AppConfig {
    let mut config = AppConfig::default();

    if let Some(ref path) = config_path_override {
        if let Some(file_config) = load_file_config(&PathBuf::from(path)) {
            config = file_config;
        }
    } else {
        if let Some(ref path) = exe_adjacent_config_path() {
            if let Some(file_config) = load_file_config(path) {
                config = file_config;
            }
        }
        if let Some(ref path) = roaming_config_path() {
            if let Some(file_config) = load_file_config(path) {
                merge_config(&mut config, file_config);
            }
        }
    }

    if let Ok(val) = std::env::var("PCAP_TSHARK_PATH") {
        if !val.is_empty() {
            config.tshark_path = Some(val);
        }
    }
    if let Ok(val) = std::env::var("PCAP_HTTP_DECODERS") {
        if !val.is_empty() {
            config.http_decoders = Some(val);
        }
    }

    let args: Vec<String> = std::env::args().collect();
    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "--tshark-path" | "-t" => {
                if i + 1 < args.len() {
                    config.tshark_path = Some(args[i + 1].clone());
                    i += 1;
                }
            }
            "--http-decoders" | "-d" => {
                if i + 1 < args.len() {
                    config.http_decoders = Some(args[i + 1].clone());
                    i += 1;
                }
            }
            _ => {}
        }
        i += 1;
    }

    config
}

fn merge_config(base: &mut AppConfig, override_cfg: AppConfig) {
    if override_cfg.tshark_path.is_some() {
        base.tshark_path = override_cfg.tshark_path;
    }
    if override_cfg.http_decoders.is_some() {
        base.http_decoders = override_cfg.http_decoders;
    }
}

pub fn save_config(
    config: &AppConfig,
    config_path_override: Option<&str>,
) -> Result<PathBuf, String> {
    let path = config_path_override
        .map(PathBuf::from)
        .or_else(roaming_config_path)
        .ok_or_else(|| "无法确定配置文件路径".to_string())?;

    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent).map_err(|e| format!("创建配置目录失败: {}", e))?;
    }

    let json =
        serde_json::to_string_pretty(config).map_err(|e| format!("序列化配置失败: {}", e))?;
    std::fs::write(&path, json).map_err(|e| format!("写入配置文件失败: {}", e))?;
    Ok(path)
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ValidationError {
    pub field: String,
    pub message: String,
}

pub fn validate(config: &AppConfig) -> Vec<ValidationError> {
    let mut errors = Vec::new();

    if let Some(ref path) = config.tshark_path {
        if path.is_empty() {
            errors.push(ValidationError {
                field: "TShark_Path".into(),
                message: "配置值不能为空".into(),
            });
        } else if !Path::new(path).exists() {
            errors.push(ValidationError {
                field: "TShark_Path".into(),
                message: format!("路径不存在: {}", path),
            });
        }
    }

    if let Some(ref path) = config.http_decoders {
        if path.is_empty() {
            errors.push(ValidationError {
                field: "Http_Decoders".into(),
                message: "配置值不能为空".into(),
            });
        } else if !Path::new(path).is_dir() {
            errors.push(ValidationError {
                field: "Http_Decoders".into(),
                message: format!("目录不存在或不是目录: {}", path),
            });
        }
    }

    errors
}

pub fn resolve_decoder_path(config_path: Option<&str>, default_dir: &str) -> PathBuf {
    match config_path {
        Some(p) if !p.is_empty() => {
            let path = Path::new(p);
            if path.is_absolute() {
                path.to_path_buf()
            } else {
                std::env::current_dir().unwrap_or_default().join(path)
            }
        }
        _ => {
            let exe_dir = std::env::current_exe()
                .ok()
                .and_then(|p| p.parent().map(|d| d.to_path_buf()))
                .unwrap_or_default();
            exe_dir.join(default_dir)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_default_config() {
        let config = AppConfig::default();
        assert!(config.tshark_path.is_none());
        assert!(config.http_decoders.is_none());
    }

    #[test]
    fn test_validate_empty_config() {
        let config = AppConfig::default();
        let errors = validate(&config);
        assert!(errors.is_empty());
    }

    #[test]
    fn test_validate_invalid_paths() {
        let config = AppConfig {
            tshark_path: Some("/nonexistent/tshark.exe".into()),
            http_decoders: Some("/nonexistent/decoders".into()),
        };
        let errors = validate(&config);
        assert_eq!(errors.len(), 2);
    }

    #[test]
    fn test_validate_empty_strings() {
        let config = AppConfig {
            tshark_path: Some("".into()),
            http_decoders: Some("".into()),
        };
        let errors = validate(&config);
        assert_eq!(errors.len(), 2);
    }

    #[test]
    fn test_resolve_decoder_path_absolute() {
        let result = resolve_decoder_path(Some("C:\\decoders"), "http-decoders");
        assert_eq!(result, PathBuf::from("C:\\decoders"));
    }

    #[test]
    fn test_resolve_decoder_path_none() {
        let result = resolve_decoder_path(None, "http-decoders");
        assert!(result.ends_with("http-decoders"));
    }
}
