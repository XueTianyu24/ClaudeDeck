//! Antigravity（Google 的 Gemini 编程工具）视角下的 skill：按它的发现规则算出实际会加载
//! 哪些，再和 Claude 的个人 skill 对照，标出「两边共用 / 仅 Claude / Antigravity 独有」。
//!
//! 规则来源：Antigravity 安装时附带的说明
//! `~/.gemini/antigravity/builtin/skills/agy-customizations/docs/`（json_configs / skills /
//! plugins 三篇）。只读，不改 `~/.gemini` 下任何文件。这里只算全局视角；各项目
//! `.agents/skills` 下的在技能页的项目作用域里看。

use std::collections::{HashMap, HashSet};
use std::fs;
use std::path::{Path, PathBuf};

use regex::Regex;
use serde::Serialize;
use serde_json::Value;

use crate::{canon, collect_skills, dir_name, skill_info_at, SkillInfo};

#[derive(Debug, Serialize)]
pub struct AgyReport {
    /// skills.json 的路径（文件存在时）
    manifest: Option<String>,
    /// Antigravity 实际加载的 skill 数
    loaded: usize,
    /// 配置里值得注意的问题（某条路径扫不到等）
    warnings: Vec<String>,
    skills: Vec<SkillInfo>,
}

pub fn gemini_dir() -> Option<PathBuf> {
    dirs::home_dir().map(|h| h.join(".gemini"))
}

pub fn installed() -> bool {
    gemini_dir().is_some_and(|g| g.join("antigravity").is_dir() || g.join("config").is_dir())
}

/// skills.json 里的一条扫描目录（已解析成绝对路径）。
struct Entry {
    dir: PathBuf,
    exclude: Vec<(String, Regex)>,
    include_only: Vec<(String, Regex)>,
}

/// 名字匹配规则：按正则整串匹配（官方示例 `experimental-.*`）；写错的正则退回按字面匹配。
fn pattern(p: &str) -> (String, Regex) {
    let re = Regex::new(&format!("^(?:{p})$"))
        .unwrap_or_else(|_| Regex::new(&format!("^{}$", regex::escape(p))).expect("escaped"));
    (p.to_string(), re)
}

fn patterns(v: &Value, key: &str) -> Vec<(String, Regex)> {
    v.get(key)
        .and_then(Value::as_array)
        .map(|a| a.iter().filter_map(Value::as_str).map(pattern).collect())
        .unwrap_or_default()
}

/// 解析 path 字段。官方说明写 `~/` 会按用户目录展开，但本机实测 Antigravity 不展开
/// （写成 `~/.claude/skills` 时一个都没扫到，改绝对路径后全部加载），所以按扫不到处理。
/// 相对路径按各项目根目录解析，全局视角里不计。
fn resolve(raw: &str, warns: &mut Vec<String>) -> Option<PathBuf> {
    let p = Path::new(raw);
    if raw == "~" || raw.starts_with("~/") || raw.starts_with("~\\") {
        warns.push(format!(
            "「{raw}」以 ~ 开头：Antigravity 实际不会展开 ~，这条扫不到，请改成绝对路径"
        ));
        None
    } else if p.is_absolute() || raw.starts_with('/') {
        Some(p.to_path_buf())
    } else {
        warns.push(format!("「{raw}」是相对路径，只在打开对应项目时生效，这里不计入"));
        None
    }
}

fn load_manifest(path: &Path, warns: &mut Vec<String>) -> Vec<Entry> {
    let Ok(text) = fs::read_to_string(path) else {
        return Vec::new();
    };
    let v: Value = match serde_json::from_str(&text) {
        Ok(v) => v,
        Err(e) => {
            warns.push(format!("skills.json 不是合法 JSON（{e}），Antigravity 会忽略整个文件"));
            return Vec::new();
        }
    };
    if v.get("inherits").is_some() {
        warns.push("skills.json 用了 inherits，这里没有展开它继承的配置，结果可能不全".into());
    }
    let mut out = Vec::new();
    for e in v.get("entries").and_then(Value::as_array).into_iter().flatten() {
        let Some(raw) = e.get("path").and_then(Value::as_str) else {
            continue;
        };
        let Some(dir) = resolve(raw, warns) else {
            continue;
        };
        if !dir.is_dir() {
            warns.push(format!("「{raw}」指向的目录不存在"));
            continue;
        }
        out.push(Entry {
            dir,
            exclude: patterns(e, "exclude"),
            include_only: patterns(e, "include_only"),
        });
    }
    out
}

/// skills.json 指向的目录（供读取命令校验路径用）。
pub fn declared_dirs() -> Vec<PathBuf> {
    gemini_dir()
        .map(|g| load_manifest(&g.join("config").join("skills.json"), &mut Vec::new()))
        .unwrap_or_default()
        .into_iter()
        .map(|e| e.dir)
        .collect()
}

/// 目录是不是插件（三种 plugin.json 位置任一存在），以及它的 plugin.json 内容。
fn plugin_manifest(dir: &Path) -> Option<Value> {
    ["plugin.json", ".antigravity-plugin/plugin.json", ".gemini-plugin/plugin.json"]
        .iter()
        .map(|f| dir.join(f))
        .find(|p| p.is_file())
        .map(|p| {
            fs::read_to_string(p)
                .ok()
                .and_then(|s| serde_json::from_str(&s).ok())
                .unwrap_or(Value::Null)
        })
}

/// 插件是否启用：config.json 里 plugins.<目录名>.enabled 优先，否则看 plugin.json 的 disabled。
fn plugin_enabled(dir: &Path, manifest: &Value, cfg: &Value) -> bool {
    let name = dir_name(dir);
    if let Some(b) = cfg
        .get("plugins")
        .and_then(|p| p.get(&name))
        .and_then(|p| p.get("enabled"))
        .and_then(Value::as_bool)
    {
        return b;
    }
    manifest.get("disabled").and_then(Value::as_bool) != Some(true)
}

/// 某个 plugins 目录下所有已启用插件里的 skill。
fn plugin_skills(plugins_root: &Path, label: &str, cfg: &Value) -> Vec<SkillInfo> {
    let mut out = Vec::new();
    let Ok(rd) = fs::read_dir(plugins_root) else {
        return out;
    };
    let none = HashMap::new();
    let nonotes = HashMap::new();
    for e in rd.flatten() {
        let p = e.path();
        let Some(m) = plugin_manifest(&p) else {
            continue;
        };
        if plugin_enabled(&p, &m, cfg) {
            let origin = format!("{label} {}", dir_name(&p));
            out.extend(collect_skills(&p.join("skills"), false, Some(&origin), &none, &nonotes));
        }
    }
    out
}

/// 路径比较用的键（Windows 路径不分大小写）。
fn key(p: &str) -> String {
    canon(Path::new(p)).to_string_lossy().to_lowercase()
}

pub fn report() -> AgyReport {
    let home = dirs::home_dir().unwrap_or_default();
    build(
        &home.join(".gemini"),
        &home.join(".claude").join("skills"),
        &crate::read_all_skill_tags(),
        &crate::read_all_skill_notes(),
    )
}

/// 生成报告。gemini = `~/.gemini`，claude_root = `~/.claude/skills`（参数化便于测试）。
fn build(
    gemini: &Path,
    claude_root: &Path,
    tags: &HashMap<String, Vec<String>>,
    notes: &HashMap<String, String>,
) -> AgyReport {
    let mut warns = Vec::new();
    let cfg: Value = fs::read_to_string(gemini.join("config").join("config.json"))
        .ok()
        .and_then(|s| serde_json::from_str(&s).ok())
        .unwrap_or(Value::Null);
    let manifest = gemini.join("config").join("skills.json");
    let entries = load_manifest(&manifest, &mut warns);
    let none = HashMap::new();
    let nonotes = HashMap::new();

    // 候选 skill，按 Antigravity 的优先级从高到低：全局目录（含其中的插件）> 内置 > skills.json。
    // 同名时高优先级的生效。skip 记录没被加载的原因（按路径键）。
    let mut cands: Vec<SkillInfo> = Vec::new();
    let mut skip: HashMap<String, String> = HashMap::new();
    let global = gemini.join("config");
    cands.extend(collect_skills(&global.join("skills"), false, Some("全局目录"), &none, &nonotes));
    cands.extend(plugin_skills(&global.join("plugins"), "插件", &cfg));
    let builtin = gemini.join("antigravity").join("builtin");
    cands.extend(collect_skills(&builtin.join("skills"), false, Some("内置"), &none, &nonotes));
    cands.extend(plugin_skills(&builtin.join("plugins"), "内置插件", &cfg));
    for en in &entries {
        let Ok(rd) = fs::read_dir(&en.dir) else {
            continue;
        };
        for e in rd.flatten() {
            let p = e.path();
            if !p.is_dir() {
                continue;
            }
            let name = dir_name(&p);
            let reason = if let Some((pat, _)) = en.exclude.iter().find(|(_, re)| re.is_match(&name)) {
                Some(format!("skills.json 把它排除了（规则「{pat}」）"))
            } else if !en.include_only.is_empty()
                && !en.include_only.iter().any(|(_, re)| re.is_match(&name))
            {
                Some("skills.json 的 include_only 没有列它".to_string())
            } else {
                None
            };
            match reason {
                Some(r) => {
                    skip.insert(key(&p.to_string_lossy()), r);
                }
                None => cands.extend(skill_info_at(&p, name, Some("skills.json".into()), &none, &nonotes)),
            }
        }
    }

    // 逐个判定是否真被加载：frontmatter 有问题的跳过，同名的只留优先级高的
    let mut by_name: HashMap<String, String> = HashMap::new(); // frontmatter name → 来源
    let mut loaded_keys: HashSet<String> = HashSet::new();
    for c in &cands {
        let k = key(&c.dir);
        if let Some(prob) = &c.fm_problem {
            skip.insert(k, format!("Antigravity 会跳过它：{prob}"));
            continue;
        }
        let nm = c.title.clone().unwrap_or_else(|| c.name.clone());
        if let Some(src) = by_name.get(&nm) {
            skip.insert(k, format!("和「{src}」里的同名 skill「{nm}」冲突，被它覆盖"));
            continue;
        }
        by_name.insert(nm, c.origin.clone().unwrap_or_default());
        loaded_keys.insert(k);
    }

    // 对照 Claude 的个人 skill（顶层 + 插件包）
    let mut out: Vec<SkillInfo> = Vec::new();
    let mut claude_keys: HashSet<String> = HashSet::new();
    for mut s in collect_skills(claude_root, true, None, tags, notes) {
        let k = key(&s.dir);
        if loaded_keys.contains(&k) {
            s.agy = Some("shared".into());
        } else {
            s.agy = Some("claude_only".into());
            s.hint = Some(
                skip.get(&k)
                    .cloned()
                    .unwrap_or_else(|| "skills.json 没有指向它所在的目录".into()),
            );
        }
        claude_keys.insert(k);
        out.push(s);
    }
    for mut c in cands {
        let k = key(&c.dir);
        if claude_keys.contains(&k) {
            continue;
        }
        c.agy = Some("agy_only".into());
        if !loaded_keys.contains(&k) {
            c.hint = skip.get(&k).cloned();
        }
        out.push(c);
    }
    out.sort_by(|a, b| a.name.to_lowercase().cmp(&b.name.to_lowercase()));

    AgyReport {
        manifest: manifest.is_file().then(|| manifest.to_string_lossy().to_string()),
        loaded: loaded_keys.len(),
        warnings: warns,
        skills: out,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn skill(dir: &Path, fm: &str) {
        fs::create_dir_all(dir).unwrap();
        fs::write(dir.join("SKILL.md"), format!("---\n{fm}\n---\n\n# body\n")).unwrap();
    }

    #[test]
    fn agy_report_classifies_skills() {
        let root = std::env::temp_dir().join(format!("claudedeck-agy-test-{}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        let claude = root.join("claude-skills");
        let gemini = root.join("gemini");
        skill(&claude.join("a"), "name: a\ndescription: 普通 skill");
        skill(&claude.join("b"), "name: b\ndescription: 被排除");
        skill(&claude.join("c"), "name: c\ndescription: 用法: 冒号后面有空格: 不合法");
        skill(&claude.join("m"), "name: m\ndescription: >\n  多行描述\n  第二行");
        skill(&claude.join("pack").join("skills").join("d"), "name: d\ndescription: 插件包里的");
        skill(&gemini.join("antigravity/builtin/skills/e"), "name: e\ndescription: 内置");
        skill(&gemini.join("antigravity/builtin/skills/a2"), "name: a\ndescription: 与 a 同名");
        fs::create_dir_all(gemini.join("config")).unwrap();
        let manifest = json!({ "entries": [
            { "path": claude.to_string_lossy(), "exclude": ["b"] },
            { "path": claude.join("pack").join("skills").to_string_lossy() },
            { "path": "~/elsewhere" }
        ]});
        fs::write(gemini.join("config/skills.json"), manifest.to_string()).unwrap();

        let r = build(&gemini, &claude, &HashMap::new(), &HashMap::new());
        let get = |n: &str| r.skills.iter().find(|s| s.name == n).unwrap();
        // 内置的 a2 与 claude 的 a 同名：内置优先级更高，claude 的 a 被覆盖
        assert_eq!(get("a").agy.as_deref(), Some("claude_only"));
        assert!(get("a").hint.as_deref().unwrap().contains("同名"));
        assert_eq!(get("a2").agy.as_deref(), Some("agy_only"));
        assert!(get("b").hint.as_deref().unwrap().contains("排除"));
        assert!(get("c").hint.as_deref().unwrap().contains("YAML"));
        assert_eq!(get("c").description.as_deref(), Some("用法: 冒号后面有空格: 不合法"));
        assert_eq!(get("m").agy.as_deref(), Some("shared"));
        assert_eq!(get("m").description.as_deref(), Some("多行描述 第二行"));
        assert_eq!(get("pack:d").agy.as_deref(), Some("shared"));
        assert_eq!(get("pack:d").origin.as_deref(), Some("pack"));
        assert_eq!(get("e").agy.as_deref(), Some("agy_only"));
        assert_eq!(get("e").origin.as_deref(), Some("内置"));
        assert_eq!(r.loaded, 4); // a2、e、m、pack:d
        assert!(r.warnings.iter().any(|w| w.contains("~/elsewhere")));
        let _ = fs::remove_dir_all(&root);
    }
}
