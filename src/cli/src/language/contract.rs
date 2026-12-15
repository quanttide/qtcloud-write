//! 契约：一次读进内存，判断层只认它。
//!
//! 与 `write` 的契约同构——一份契约 = 一类介质的验收标准。查找顺序：
//! `--rules` → 环境变量 `QTCLOUD_WRITE_LANGUAGE_CONTRACT` → 从当前目录往上找
//! `src/language/default-contract.toml` → 用户级 `~/.config/qtcloud-write/language/`
//! → 内嵌默认（升级自带）。

use std::collections::HashMap;
use std::path::{Path, PathBuf};

use serde::Deserialize;

pub const CONTRACT_FILE: &str = "default-contract.toml";
pub const CONTRACT_ENV: &str = "QTCLOUD_WRITE_LANGUAGE_CONTRACT";
const CONTRACT_RELATIVE: [&str; 2] = [
    "src/language/default-contract.toml",
    "src/cli/src/language/default-contract.toml",
];

/// 内嵌默认：三层都空时的兜底，与仓里那份同源（`include_str!` 同一个文件）。
pub(crate) const EMBEDDED: &str = include_str!("default-contract.toml");

#[derive(Debug, Clone, Deserialize, Default)]
pub struct Contract {
    #[serde(default)]
    pub scope: Scope,
    #[serde(default)]
    pub banned: HashMap<String, BannedEntry>,
    #[serde(default)]
    pub required: HashMap<String, Vec<String>>,
    #[serde(default)]
    pub placement: Placement,
    #[serde(default)]
    pub numbers: Numbers,
    #[serde(default)]
    pub syntax: Syntax,
    #[serde(default)]
    pub voice: Voice,
}

#[derive(Debug, Clone, Deserialize, Default)]
pub struct Scope {
    #[serde(default)]
    pub include_default: Vec<String>,
    #[serde(default)]
    pub exclude: Vec<String>,
}

#[derive(Debug, Clone, Deserialize, Default)]
pub struct BannedEntry {
    #[serde(default)]
    pub advice: String,
    /// 出处原话：给人读的，判定不读它，但出库/复核时要照着它查
    #[serde(default)]
    #[allow(dead_code)]
    pub evidence: String,
    /// 这个词属于哪些语境。文件在 front matter 里声明了其中之一，就不报这个词。
    #[serde(default)]
    pub contexts: Vec<String>,
}

#[derive(Debug, Clone, Deserialize, Default)]
pub struct Placement {
    #[serde(default)]
    pub banned_paths: HashMap<String, String>,
}

#[derive(Debug, Clone, Deserialize, Default)]
pub struct Numbers {
    #[serde(default)]
    pub denominator_patterns: Vec<String>,
    #[serde(default)]
    pub source_words: Vec<String>,
    #[serde(default)]
    /// 要追分母的单位：写着给人看，判定按正则走，暂不读这张表
    #[allow(dead_code)]
    pub units: Vec<String>,
}

#[derive(Debug, Clone, Deserialize, Default)]
pub struct Syntax {
    #[serde(default)]
    pub max_sentence_chars: usize,
    #[serde(default)]
    pub max_sentence_error_chars: usize,
    #[serde(default)]
    pub max_de_chain: usize,
    #[serde(default)]
    pub max_commas: usize,
    #[serde(default)]
    pub max_nominal: usize,
    #[serde(default)]
    pub max_paragraph_chars: usize,
    /// 「由你定」这类把结论推回给读者的收尾。值里写正则。
    #[serde(default)]
    pub push_to_reader_patterns: Vec<String>,
    /// 「三件事：A、B、C」这类先报件数再罗列。值里写正则。
    #[serde(default)]
    pub count_then_list_patterns: Vec<String>,
}

#[derive(Debug, Clone, Deserialize, Default)]
pub struct Voice {
    #[serde(default)]
    pub max_internal_ids: usize,
    /// 一段里反引号标识符达到这个数，就认定是列举段（参数表、字段表），不报「没对读者说话」
    #[serde(default)]
    pub min_listed_ids: usize,
    #[serde(default)]
    pub reader_words: Vec<String>,
}

/// 找默认契约：环境变量 → 当前目录往上 → 用户级目录；三层都空返回 `None`，
/// 由 [`Contract::load`] 退回内嵌默认。
///
/// 环境变量指向不存在的文件是硬错，不吞——显式配了就要生效，配错了要喊。
/// 用户级 `~/.config/qtcloud-write/language/` 是给想改阈值的人留的，缺省不落盘：
/// 落盘副本不随升级刷新，就是双源漂移的来源。
pub fn find_contract() -> Result<Option<PathBuf>, String> {
    let start = std::env::current_dir().map_err(|error| format!("读不到当前目录：{error}"))?;
    find_contract_from(
        std::env::var(CONTRACT_ENV).ok(),
        start,
        std::env::var("HOME").ok(),
    )
}

/// 纯函数形式的查找：入参显式传入，不碰进程级环境——把每个分支都钉住，
/// 测试也不用抢 `env::set_var`（并行跑会互相踩）。
pub(super) fn find_contract_from(
    from_env: Option<String>,
    start: PathBuf,
    home: Option<String>,
) -> Result<Option<PathBuf>, String> {
    if let Some(value) = from_env.filter(|value| !value.is_empty()) {
        let path = PathBuf::from(&value);
        if path.is_file() {
            return Ok(Some(path));
        }
        return Err(format!("{CONTRACT_ENV} 指向的契约不存在：{value}"));
    }

    let mut current = Some(start.as_path());
    while let Some(dir) = current {
        for relative in CONTRACT_RELATIVE {
            let candidate = dir.join(relative);
            if candidate.is_file() {
                return Ok(Some(candidate));
            }
        }
        current = dir.parent();
    }

    if let Some(home) = home.filter(|value| !value.is_empty()) {
        let user_level = Path::new(&home)
            .join(".config/qtcloud-write")
            .join("language")
            .join(CONTRACT_FILE);
        if user_level.is_file() {
            return Ok(Some(user_level));
        }
    }
    Ok(None)
}

impl Contract {
    /// 读契约：给了路径就用它（读不了就报错，不兜底）；否则按 [`find_contract`] 查找，
    /// 三层都空退回内嵌默认——升级自带，不再靠手工同步落盘副本。
    pub fn load(path: Option<&Path>) -> Result<Self, String> {
        let (text, source) = match path {
            Some(given) => (
                std::fs::read_to_string(given)
                    .map_err(|error| format!("契约读不了 {}：{error}", given.display()))?,
                given.display().to_string(),
            ),
            None => match find_contract()? {
                Some(target) => (
                    std::fs::read_to_string(&target)
                        .map_err(|error| format!("契约读不了 {}：{error}", target.display()))?,
                    target.display().to_string(),
                ),
                None => (EMBEDDED.to_string(), "内嵌默认".to_string()),
            },
        };
        toml::from_str(&text).map_err(|error| format!("契约 {source} 格式不对：{error}"))
    }
}
