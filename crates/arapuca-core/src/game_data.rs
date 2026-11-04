//! Módulo de carregamento e resolução XDG para definições de jogo externas (cilada.json).

use std::path::{Path, PathBuf};

/// Conteúdo embutido do arquivo canônico de dados do jogo como fallback de alta resiliência.
pub const EMBEDDED_CILADA_JSON: &str = include_str!("../../../data/cilada.json");

/// Resolve o caminho para o arquivo de dados do jogo seguindo a ordem de precedência:
/// 1. Caminho explícito customizado (se fornecido)
/// 2. Variável de ambiente `ARAPUCA_GAME_PATH`
/// 3. Diretório local (`./data/cilada.json` ou `./cilada.json`)
/// 4. XDG Config (`$XDG_CONFIG_HOME/arapuca/cilada.json` ou `~/.config/arapuca/cilada.json`)
/// 5. XDG Data (`$XDG_DATA_HOME/arapuca/cilada.json` ou `~/.local/share/arapuca/cilada.json`, `/usr/share/arapuca/cilada.json`)
pub fn resolve_game_data_path(custom: Option<&Path>) -> Option<PathBuf> {
    if let Some(p) = custom {
        return if p.exists() {
            Some(p.to_path_buf())
        } else {
            None
        };
    }

    if let Ok(env_path) = std::env::var("ARAPUCA_GAME_PATH") {
        let p = PathBuf::from(env_path);
        if p.exists() {
            return Some(p);
        }
    }

    // Diretório local
    let local_data = PathBuf::from("data/cilada.json");
    if local_data.exists() {
        return Some(local_data);
    }
    let local_root = PathBuf::from("cilada.json");
    if local_root.exists() {
        return Some(local_root);
    }

    // XDG Config
    if let Ok(config_home) = std::env::var("XDG_CONFIG_HOME") {
        let p = PathBuf::from(config_home)
            .join("arapuca")
            .join("cilada.json");
        if p.exists() {
            return Some(p);
        }
    } else if let Ok(home) = std::env::var("HOME") {
        let p = PathBuf::from(home)
            .join(".config")
            .join("arapuca")
            .join("cilada.json");
        if p.exists() {
            return Some(p);
        }
    }

    // XDG Data
    if let Ok(data_home) = std::env::var("XDG_DATA_HOME") {
        let p = PathBuf::from(data_home).join("arapuca").join("cilada.json");
        if p.exists() {
            return Some(p);
        }
    } else if let Ok(home) = std::env::var("HOME") {
        let p = PathBuf::from(home)
            .join(".local")
            .join("share")
            .join("arapuca")
            .join("cilada.json");
        if p.exists() {
            return Some(p);
        }
    }

    // Sistema global
    let sys_usr_local = PathBuf::from("/usr/local/share/arapuca/cilada.json");
    if sys_usr_local.exists() {
        return Some(sys_usr_local);
    }
    let sys_usr = PathBuf::from("/usr/share/arapuca/cilada.json");
    if sys_usr.exists() {
        return Some(sys_usr);
    }

    None
}

/// Carrega o conteúdo JSON da definição do jogo com fallback interno resiliente embutido.
pub fn load_game_json(custom: Option<&Path>) -> String {
    if let Some(content) =
        resolve_game_data_path(custom).and_then(|path| std::fs::read_to_string(path).ok())
    {
        return content;
    }
    EMBEDDED_CILADA_JSON.to_string()
}
