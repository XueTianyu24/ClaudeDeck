# 更新日志

本项目所有重要变更都记录在此文件。

格式参考 [Keep a Changelog](https://keepachangelog.com/zh-CN/1.1.0/)，
版本号遵循 [语义化版本](https://semver.org/lang/zh-CN/)。

## [0.12.14] - 2026-11-30

### 新增
- **启动器目录可按名称排序**：目录列表上方新增「最近使用 / 名称 A→Z」切换，目录多了也能按字母找。名称排序按文件夹名、不分大小写，数字按数值比（`Proj2` 排在 `Proj10` 前），同名文件夹再按完整路径分先后。选择存进 `ui-prefs.json`，重启后保持。列表上方同时显示目录总数。
  - 关键改动：`src/LauncherView.tsx`、`src/prefs.ts`（新偏好键 `cd-launcher-sort`）、`src/App.css`（`.lc-listbar` / `.lc-sort`）。

> 验证：`tsc --noEmit` 通过；新包真机：26 个目录切到「名称 A→Z」后按字母排列（claude_work 与 ClaudeDeck 相邻，GameLimiter 在 GameLimiter-pub 前），`ui-prefs.json` 写入 `cd-launcher-sort: name`，重启后仍是名称排序；深浅主题截图检查过。

## [0.12.13] - 2026-11-30

### 新增
- **技能页新增 Antigravity 视角**：同时用 Google Antigravity（Gemini 编程工具）的话，「技能来源」多一个 Antigravity 选项（本机检测到 `~/.gemini` 才显示）。按 Antigravity 自带说明里的加载规则，算出它实际会加载哪些 skill，并和 Claude 的个人 skill 对照：
  - **三种标记**：两边共用、仅 Claude、Antigravity 独有，可按这三类筛选；「仅 Claude」排最前，内置 skill 排最后。
  - **说明为什么没加载**：被 `~/.gemini/config/skills.json` 的 `exclude` 排除（写明是哪条规则）、frontmatter 不合法或缺 `name` / `description`（Antigravity 会整个跳过）、同名被更高优先级的覆盖、`skills.json` 根本没指向它所在的目录。
  - **配置提醒**：`skills.json` 里用 `~/` 开头的路径（本机实测 Antigravity 不展开 `~`，扫不到）、相对路径、指向不存在的目录、不是合法 JSON，都会在顶部提示。
  - 来源覆盖全局 `~/.gemini/config/skills/`、已启用插件里的 skill、Antigravity 内置 skill、`skills.json` 声明的目录；插件是否启用按 `config.json` 优先、`plugin.json` 兜底。只读，不改 `~/.gemini` 下任何文件。
- **个人技能补上插件包里的 skill**：`~/.claude/skills` 下套了一层的插件包（如 `doc-management/skills/*`、`toolbox/skills/*`）以前完全不显示，现在列出来，名字记成 `包名:skill名`（与 Claude Code 里的调用写法一致），带「插件包」标签，可打标签、写备注，不能单独删除。
- **项目技能加上 Antigravity 的 `.agents/skills`**：项目作用域同时列 `.claude/skills` 和 `.agents/skills`（以及 `.agent`、`_agents`、`_agent`），后者标「Antigravity」，frontmatter 有问题的会注明 Antigravity 会跳过。

### 修复
- **多行描述显示成「>」**：SKILL.md 的 `description` 用 `>` 或 `|` 写多行时，卡片上只显示一个符号。frontmatter 改为按 YAML 正式解析，多行描述正常显示；YAML 不合法时退回逐行解析，照样有标题和描述。
- 回收站条目的说明文字去掉间隔点「·」。

### 内部
- 读取 SKILL.md、文件结构、打开目录三个命令改为按 skill 目录定位（`read_skill_at` / `list_skill_files_at` / `open_skill_dir_at`），并校验目录必须在已知 skill 来源下（个人 skills、`~/.gemini`、已添加的项目、`skills.json` 声明的目录），取代原来按名字 + 项目目录拼路径的 `read_skill` / `list_skill_files` / `open_skill_dir`。不同来源可能有同名 skill，界面的展开状态和内容缓存也改按目录记。
- 新依赖：`yaml-rust2`（解析 frontmatter）、`regex`（`skills.json` 的排除规则是正则，原已是间接依赖）。
- 关键改动：`src-tauri/src/agy.rs`（新）、`src-tauri/src/lib.rs`（`SkillInfo` 加 `origin` / `agy` / `hint`，`parse_skill_meta` / `collect_skills` / `list_project_skills`，新命令 `list_agy_skills` / `agy_installed`）、`src/SkillView.tsx`、`src/App.css`。

> 验证：`cargo test --lib` 22/22 通过（新增 `agy_report_classifies_skills`：排除规则、不合法 YAML、多行描述、插件包、内置同名覆盖、`~/` 路径提醒）；`tsc --noEmit` 通过。新包真机：Antigravity 视角加载 67 个（两边共用 51、内置 16），仅 Claude 5 个（4 个被 `skills.json` 排除、`mailuo-dirmap` 因 YAML 不合法被跳过），与独立用 PyYAML 校验全部 frontmatter 的结果一致；个人视图 49→56 个（补上插件包 7 个）；未登记目录的读取请求被拒；深浅两套主题截图检查过。

## [0.12.12] - 2026-11-08

### 修复
- **定时开窗不再"假成功"**：以前只要 `claude -p` 正常退出就显示"开窗成功"，但如果触发时已经有窗口在计时（比如你自己先用了 Claude），这条消息只会落进旧窗口，并没有开出新窗口。实测 11/8：14:13 自己用 Claude 开了窗口，17:10 定时开窗显示成功，实际没开新窗口；那个窗口 19:10 到期后一直空着，直到 21:15 才因为再次使用开了新窗口。
  - **读官方重置时间**：开窗改用 `--output-format stream-json --verbose`，从官方 CLI 输出的 `rate_limit_event` 里读当前 5 小时窗口的重置时间。剩余超过 4 小时 50 分算新开的窗口（官方把窗口起点往下取整到 10 分钟），否则就是落进了已有窗口。
  - **自动补开**：落进已有窗口时，排在那个窗口到期 1 分钟后补开一次，让窗口接上。补开时间过了 30 分钟还没跑（电脑睡眠或 app 没开）就放弃，不会在奇怪的时间突然开窗。
  - **结果如实显示**：面板显示"当前窗口几点重置""几点自动补开"；上次结果按类别着色（新窗口、已有窗口、失败）。
  - **开窗记录**：面板里新增可展开的开窗记录（最近 30 次），包括定时、补开、手动三种来源。电脑睡眠期间错过的触发点也会补记一条，不再无声无息地漏掉。
  - 「立即开窗一次」改为在后台线程执行，点了不会卡住界面。
  - 关键改动：`src-tauri/src/lib.rs`（`WarmupOutcome` / `parse_five_hour_reset` / `classify_warmup` / `record_missed_triggers`，`ScheduleConfig` 新增 `last_reset_ms` / `relay_at_ms` / `history`，`scheduler_loop` 加补开与睡眠补记）、`src/WarmupScheduler.tsx`、`src/App.css`。

> 验证：`cargo test --lib` 21/21 通过（新增 `warmup_parse_reset` / `warmup_result_error` / `warmup_classify`，用例取自本机实测输出）、`tsc --noEmit` 通过；新包真机跑 22:10 定时触发，22:10:28 记下"已有窗口在计时（次日 02:10 重置）"，排好 02:11 补开，开窗记录有这一条，预热会话照常清理。

## [0.12.11] - 2026-11-03

### 优化
- **会话越多不再越卡**：原来每次切到「会话监控」页，都要把全部会话记录从头重读一遍来算花费（本机 660 个会话、2 GB，实测 3.2–3.8 秒），列会话列表再读一遍每个文件的头尾（约 0.5 秒）。而且这些命令跑在主线程，读盘期间整个窗口是冻住的。耗时跟会话总量成正比，会越用越慢。
  - **算过的记住**：花费统计和会话列表都按「文件大小 + 修改时间」缓存每个会话文件的解析结果。旧会话的文件不会再变，只有正在跑的会话才重读。实测切页时花费统计 3.26 秒降到 23 毫秒，会话列表 533 毫秒降到 16 毫秒；缓存约占 31 MB 内存。用量计费页用的是同一套统计，也一起变快。
  - **跨文件去重不变**：缓存的是去重前的逐条记录，resume 复制到新文件的同一条消息照旧在汇总时只计一次。对本机全量数据逐会话、逐模型、逐日比对新旧结果，除比对期间仍在写入的当前会话外完全一致。
  - **重活挪到后台线程**：会话列表、全文检索、会话预览与查看全文、花费统计、用量报告改为后台线程执行，开 app 后第一次统计时窗口也能正常操作。
  - 关键改动：`src-tauri/src/usage.rs`（`file_cache` / `parse_file` / `build_report_in`，命令改 async）、`src-tauri/src/lib.rs`（`off_main`、`recent_cache` / `cached_recent_session`，6 个会话相关命令改 async）。

> 验证：`cargo test --lib` 18/18 通过（新增 `report_cache_dedup_and_refresh`：续接会话的重复消息只计一次、文件追加后重读、删除后剔除）；本机全量数据新旧报告逐项比对一致。

## [0.12.10] - 2026-10-18

### 优化
- **定时开窗固定用 Haiku**：开窗原本跟随 claude 的默认模型（现为 Opus 5.5），每次带着整套 CLAUDE.md 和技能清单，一次约 $0.36 等价额度；5 小时窗口按账号起算、与模型无关，改为 `claude -p --model haiku` 后实测一次约 $0.006，省约 60 倍。定时触发和「立即开窗一次」都走同一个 `run_warmup`，一处改两处生效。界面说明同步。关键改动：`src-tauri/src/lib.rs`（`WARMUP_MODEL` 常量 + `run_warmup` 命令拼接）、`src/WarmupScheduler.tsx`（说明文字）。
- 定时开窗面板的「上次结果」和 Routines 教程标题去掉「·」分隔，改用逗号、冒号。

> 验证：`tsc --noEmit`、`cargo check` 通过；新包里点「立即开窗一次」显示开窗成功，抓到的预热会话里回复模型为 `claude-haiku-5-5`，会话随后被自动清理。

## [0.12.9] - 2026-10-07

### 修复
- **用量计费跟上新一代 Claude 模型定价**（对齐官方费率卡 2026-10）：
  - **Opus 5 / Opus 5.5 原来误按老 Opus 价 $15/$75 计**（模型 id 不含 `opus-4-x`，落进了老价兜底），花费被高估 3–4 倍。现 Opus 5 = $5/$25（同 4.5–4.8），Opus 5.5 = $4/$20、缓存读 $0.20（0.05×）。
  - **Sonnet 5** 的 $2/$10 已由 intro 价转为标准价（原计划 9/1 涨到 $3/$15 取消），改按 $2/$10；新增 **Sonnet 5.5** 同价。Sonnet 4.x / 3.x 仍为 $3/$15。
  - 新增 **Fable 5.1 / Mythos 5.1**：输入输出同 Fable 5（$10/$50），缓存读降到 $0.25（0.025×）。
  - 费率参考表补齐新行（Fable 5.1、Opus 5.5、Sonnet 5.5 单列），说明文字更新。
  - 关键改动：`src-tauri/src/usage.rs`（`find_pricing` 新增 `OPUS_55` / `SONNET_5` / `FABLE_51` 及匹配顺序、`list_pricing` 表、单测）、`src/UsageView.tsx`（费率说明）。

> 验证：`cargo test --lib` 17/17 通过（新增 Opus 5/5.5、Sonnet 5/5.5、Fable/Mythos 5.1 定价断言），`tsc --noEmit` 通过。

## [0.12.8] - 2026-09-05

### 修复 / 优化
- **其余界面偏好一并搬到后端持久化**：继 v0.12.7 修主题之后，把**通知设置**（桌面通知开关 / 提示音时长 / 完成阈值 / 关窗到托盘）、**更新代理**、**会话分组展开状态**、**技能视图 grid–list**、**「忽略此版本」记录**全部改为后端同步落盘，一并存进 `%APPDATA%/ClaudeDeck/ui-prefs.json`。这些原本同样只在 webview 的 localStorage 里，会被托盘退出 / 更新重启 / taskkill 这类硬退出吞掉（通知阈值等真配置丢了最难察觉）。后端改为通用的 key→字符串偏好表（`get_ui_prefs` / `set_ui_pref`），值的含义由前端解释，**以后新增偏好项零后端改动**；前端新增 `src/prefs.ts` 统一收口（`setPref` 双写快取+后端、`syncPrefs` 启动校正、`migrateMissing` 老用户迁移），localStorage 只保留作首屏免闪烁的快取。老版本升级上来会自动把本地已有设置迁进文件，无需重设。关键改动：`src-tauri/src/lib.rs`（`UiPrefs` 改 BTreeMap + `set_ui_pref`，含 v0.12.7 的 `theme` 旧键迁移）、`src/prefs.ts`（新增）、`src/App.tsx`、`src/SkillView.tsx`。

> 验证：`tsc --noEmit` 与 `cargo check` 均通过。

## [0.12.7] - 2026-09-04

### 修复
- **主题选择重启后不记住**：深/浅主题原本只写在 webview 的 `localStorage`，而 Chromium 的 localStorage 是**延迟批量落盘**的（秒级）；托盘「退出」走 `app.exit(0)`、更新重启、build 前 taskkill 都等价硬退出，刚切换的值可能还没写进 leveldb 就被丢弃 → 下次启动读回旧值。现改为**后端同步写文件持久化**（`%APPDATA%/ClaudeDeck/ui-prefs.json`，与 `launcher.json` 同款），`localStorage` 只保留作首屏免闪烁的快取；启动时以后端值为准，后端值读回前不回写，避免旧值覆盖新值。老用户首次升级（文件不存在）自动把当前 localStorage 的主题迁移进去。关键改动：`src-tauri/src/lib.rs`（`UiPrefs` + `get_ui_prefs` / `set_ui_theme`）、`src/App.tsx`（主题读写改走后端 + `themeLoaded` 竞态守卫）。

> 验证：`tsc --noEmit` 与 `cargo check` 均通过。

## [0.12.6] - 2026-07-09

### 新增 / 优化
- **技能视图支持查看「项目级专属技能」**：顶部新增「技能来源」切换条——`个人`（`~/.claude/skills`，默认）+ 手动添加的项目目录 + 「＋ 添加项目目录」（原生文件夹选择器）。选中某项目即列出该项目 `<项目>/.claude/skills/` 下的专属技能，查看 SKILL.md 全文 / 文件结构 / 打开目录 / 复制技能名 / 搜索 / 排序均照常。**项目技能为只读**：不做标签 / 备注 / 删除 / 回收站（避免与个人技能按名共用标签库串号，也避免误删项目文件）。添加的项目目录持久化在 `%APPDATA%\ClaudeDeck\skill-projects.json`；移除只从列表删、不动项目文件。兼容项目里小写 `skill.md` 且无 frontmatter 的技能（标题回退为目录名）。关键改动：`src-tauri/src/lib.rs`（`resolve_skills_root`/`collect_skills`/`find_skill_md` 重构 + `list_project_skills` + `skill_projects_list/add/remove` + `read_skill`/`list_skill_files`/`open_skill_dir` 加可选 `project_dir` 参数）、`src/SkillView.tsx`（作用域切换 + 只读模式）、`src/App.css`（`.skill-scope`）。

> 验证：`tsc --noEmit` 与 `cargo check` 均通过，release 完整构建成功。

## [0.12.5] - 2026-07-08

### 新增 / 优化
- **会话监控「收藏夹」补齐会话大小 / 花费 / 时间**：收藏夹每行原本只有标题+项目，现在与「最近会话」一致显示**文件大小 + 累计花费（$）+ 最后活跃时间**（悬停花费看消息数/token，含未定价模型标 `+`）。悬空项（jsonl 已删，`missing`）不显示这些（文件已不存在）。后端 `FavoriteView` 新增 `size_bytes` / `last_active_ms`（`favorites_list` 里一次 `fs::metadata` 同时拿存在性/大小/mtime）；花费复用现有 `costMap`（按 session_id，无需新命令）。关键改动：`src-tauri/src/lib.rs`（`FavoriteView` + `favorites_list`）、`src/App.tsx`（`FavoriteView` 类型 + `favAsSession` + `renderFavRow`）。

> 验证：`tsc --noEmit` 与 `cargo check` 均通过，release 完整构建成功。

## [0.12.4] - 2026-07-08

### 新增 / 优化
- **用量计费「周期速览」新增「自定义」区间**：日/周/月之外多一档「自定义」，选中后出「从 / 到」两个日期选择器，查看**任意日期区间**的 $/token 消耗——顶部「区间合计」直给该区间总费用 + 总 token + 消息数 + 天数，下方表格按日列出区间内每天（每行仍可展开「按模型 / 按会话」计费详情），费用趋势图同步显示区间每日柱（最多 92 天）。纯本地：复用后端已有的本地时区日桶，前端过滤区间再聚合，**不联网、不碰账号级数据**，只反映本机消耗、不与共享账号其他设备混合。默认区间为最近 30 天。关键改动：`src/UsageView.tsx`（custom 分支 + 区间合计 + 日期选择器）、`src/UsageCharts.tsx`（趋势图支持 custom 档）、`src/App.css`（`.usage-custom-range`）。

> 验证：`tsc --noEmit` 通过，release 完整构建成功。

## [0.12.3] - 2026-07-08

### 修复
- **会话全文「仅用户提问」不再展开 skill 全文**：调用 skill 时，Claude Code 会把整份 SKILL.md 作为一条 `user` 消息注入（以 `Base directory for this skill: <路径>` 开头、**不含 `<command-name>` 标签**），旧的清洗逻辑只认斜杠命令标签、抓不到它，导致「仅用户提问」模式里把 skill 文档整份展开成一条超长"提问"。修复：`cleanUserText` 增加对该注入格式的识别，折叠为 `⌘ skill: <skill 名>` 占位。显示、复制整会话、导出 .md 三处共用此清洗，一并生效。关键改动：`src/SessionFullView.tsx`（`cleanUserText`）。

## [0.12.2] - 2026-07-06

### 新增 / 优化
- **会话全文查看新增「导出 .md」+ 三档详略**：可把任意历史会话导出为干净 Markdown 文件，供另一个会话 `Read`（"会话 A 读会话 B"场景）。三档：**全文**（完整对话）/ **仅折叠代码**（保留全对话、代码块折叠成 `[代码块·N 行]` 占位省 token）/ **精简**（每轮 Claude 只留最后一条文本即结论 + 折叠代码）。导出与「复制整会话」都跟随所选档位；导出走系统保存对话框选路径 → 后端写盘。内容作用在已清洗的 user/assistant 文本层（工具往返 / 思维链早已剔除，skill 调用只留命令名）。关键改动：`src/SessionFullView.tsx`（`foldCodeBlocks` / 三档 `turnsToMarkdown` / `doExport`）、`src-tauri/src/lib.rs`（新增 `export_session_md` 命令）。

> 验证：`tsc --noEmit` 与 `cargo check` 均通过，release 完整构建成功，曹少真机验收 OK。

## [0.12.1] - 2026-07-04

### 新增 / 优化
- **定时开窗自动清理预热会话**：定时触发与「立即开窗一次」时，为本次预热开窗指定专属会话 ID（`claude -p --session-id <uuid>`），开窗成功后**自动删除**产生的「ok→OK」垃圾会话 jsonl，不再污染会话监控列表。删除为 best-effort（删失败不影响开窗结果），跨平台按会话 ID 在 projects 子目录精确匹配。关键改动：`src-tauri/src/lib.rs`（`run_warmup` + 新增 `delete_warmup_session`）、`src-tauri/Cargo.toml`（新增 `uuid` 依赖）。
- **记忆编辑「分屏实时预览」**：编辑全局 CLAUDE.md 与项目 MEMORY.md 索引时，改为**左源码 + 右实时渲染**的分屏预览（输入即刷新，渲染跟随双主题），顶栏「预览」开关可切回源码独占整宽，窄屏自动上下堆叠。源码原样存盘、绝不重排文件格式（故未采用会反序列化 md 的所见即所得方案）。关键改动：`src/MemoryView.tsx`（`renderEditor` 内联渲染 + `previewOn` 状态）、`src/App.css`（`.mem-editor-split` / `.mem-editor-preview`）。

> 验证：`tsc --noEmit` 与 `cargo check` 均通过，release 完整构建成功，曹少真机验收 OK。

## [0.12.0] - 2026-07-02

### 新增 / 优化
- **品牌焕新：ClaudeDeck → Beacon（灯塔）**。应用显示名、窗口标题、顶栏 logo 全面换新（**exe 文件名与安装标识仍为 ClaudeDeck**，保证老用户自动更新链路不断）；顶栏新增签名元素——有活跃会话时安静呼吸的**信标光点**。
- **全新双主题**（用 Claude Design 看样评审后落地）：
  - **深色「夜航」**：深靛夜海底色 × 灯塔暖金强调色；
  - **浅色「海图室」**：雾白纸面 × 墨蓝 × 深海青强调 + 黄铜点缀，带极淡海图网格底纹。图表颜色读 CSS 变量自动跟随。
- **全站 emoji 换 lucide 线性图标**（约 60 处持久 UI：区块标题/按钮/头像/设置/弹窗/技能页/记忆页等），观感统一克制；瞬时 toast 文案与 ⚠️ 警示语保留。
- **品牌字体**：Space Grotesk（拉丁标题/导航）+ JetBrains Mono（数据/时间/费用），随包分发离线可用，中文回落系统字体。
- **全新应用图标**：暖金菲涅尔透镜信标（`scripts/make_logo.py` 程序化重绘，夜海 squircle + 三棱线透镜 + 光线 + 底部深海青暗示），窗口/托盘/安装包/macOS 全套重生成。
- **用量计费：周期行展开「计费详情」**（随本版发布）：日/周/月速览每行点击展开——左「按模型」全列（费用横条 + tokens + 消息数）、右「按会话」费用前 10（项目名 + id，余量折叠合计）；周/月自动跨日聚合。
- 升级提示：桌面/开始菜单快捷方式图标由 Windows 缓存控制，装完新版若仍显示旧图标，注销一次或等系统自刷新即可。

## [0.11.1] - 2026-07-02

### 修复 / 优化
- **自动更新在国内网络下的可靠性**。更新源与安装包在 GitHub 资产 CDN（`objects.githubusercontent.com`），国内直连时通时断（实测多次检查才成功一次）：
  - **⚙️ 关于区新增「更新代理」**：填本地代理（如 `http://127.0.0.1:7897`，与启动器代理一致即可）后，检查更新与下载安装都稳定走代理（官方插件原生 proxy 支持，存 localStorage）。
  - **检查失败自动重试一次**（隔 2s），瞬时抖动不再直接退化成「打开下载页」；失败原因记录到控制台。
  - 新增隐藏诊断 `ClaudeDeck.exe --check-update-cli`：直接跑官方 updater 检查，结果写 `%TEMP%\claudedeck-update-check.log` 后退出，排查更新问题用。
  - 关键改动：`src/App.tsx`（代理输入 + 重试 + `UPDATE_PROXY_KEY`）、`src-tauri/src/lib.rs`（诊断入口）。

## [0.11.0] - 2026-07-02

### 新增 / 优化
- **新增「🔔 通知」标签页**。桌面通知（完成/等待开关、阈值、静音、提示音时长、测试）与手机推送（Bark / PushPlus 双渠道、测试、安装/卸载）从右上角设置弹层搬到独立 tab，两张卡片并排（窄屏堆叠）。右上角 🔔 改 ⚙️「通用设置」，只留托盘行为 / 会话保留 / 关于与检查更新，并留了指引文案。
- **会话记录保留期开关（⚙️ 通用设置 → 🗂 会话记录保留）**。Claude Code 官方默认**启动时删除 30 天前的会话记录**（`cleanupPeriodDays`）；现可在 app 里自主控制：自定义天数 + 快捷 90 天 / 1 年 / 永久（36500 天等效）/ 恢复默认，写入 `~/.claude/settings.json`（改前自动备份、其它配置原样保留），下次启动 claude 生效。面板明确警示「调小会删掉更早记录且不可恢复」。
- **收藏夹会话可快速查看内容**。收藏行与最近会话行一致：点行展开「最近几条预览」+「📄 查看全文」进全文弹窗（复用同一套组件与后端命令）；悬空项（记录已删）不可点。
- **「按项目浏览」一次列全 + 默认折叠 + 记忆展开状态**。后端 `list_recent_sessions` 支持 `limit=0` 全量，前端固定全量加载、移除「加载更多」按钮（每会话只读文件头尾小块，全量也轻）；分组**默认全折叠**只看项目列表，展开过哪些组记 localStorage、重启保持，新项目默认折叠。
  - 关键改动：`src/App.tsx`（通知 tab 视图 + 设置弹层瘦身 + `renderDetail` 抽取共用 + `favAsSession` + `expandedGroups` 持久化 + `saveCleanup`）、`src/App.css`（`.notify-*` / `.cleanup-*` / 收藏行详情换行）、`src-tauri/src/lib.rs`（`get_cleanup_config` / `set_cleanup_period`、`list_recent_sessions` limit=0 全量）。

## [0.10.0] - 2026-07-02

### 新增 / 优化
- **在线自动更新升级为官方 `tauri-plugin-updater`**（参考 claude-code-history-viewer 同款方案）。安装版发现新版后弹窗一键更新：**下载（带进度条 + minisign 签名验证）→ 静默安装 → 自动重启进新版**，全程不用去下载页。
  - **签名验证**：每个安装包发版时用本机私钥签名（`.sig`），应用内置公钥验证，杜绝下载被篡改的安装包（替代 v0.9.12 自实现方案的「仅 HTTPS」）。
  - **更新源**：Release 附带的 `latest.json`（`scripts/make-latest-json.ps1` 发版时生成上传），插件按它比版本 + 拿签名。
  - **重启兜底**：官方 `relaunch()` 在 mac 有已知上游 bug（tauri#13923 等）——新增 `force_quit_and_relaunch` 命令，用游离辅助进程**等本进程完全退出**再拉起新版（否则 single-instance 插件会把新进程当重复启动唤回旧窗口）。
  - **兜底链**：插件检查失败（某版缺 latest.json / mac 包未签名 / 网络异常）自动退回 GitHub API 探测，弹窗退化为「打开下载页」手动更新；便携版 exe 无法原地更新，同样走下载页。
  - v0.9.12 的 curl 自实现下载器（`start_update_download` 等四命令）退役。
  - 关键改动：`src-tauri/tauri.conf.json`（`plugins.updater` 公钥/endpoint + `createUpdaterArtifacts`）、`src-tauri/Cargo.toml` + `package.json`（updater/process 插件）、`src-tauri/src/lib.rs`（注册插件 + `force_quit_and_relaunch`，删旧下载器）、`src/UpdateModal.tsx`（换官方插件下载安装流）、`src/App.tsx`（插件检查为主 + API 兜底）、`src-tauri/capabilities/default.json`、`scripts/make-latest-json.ps1`（新）。
  - ⚠️ 一键自动更新从 **v0.10.0 起**生效（旧版用户收到的还是旧弹窗/横幅）；mac 自动更新待 mac 侧构建接入签名后启用。

## [0.9.14] - 2026-07-02

### 新增 / 优化
- **用量计费：新增 Claude 5 家族定价**。费率表加入 **Fable 5 / Mythos 5**（input $10 / output $50 每百万 token，缓存读 $1 / 写5m $12.5 / 写1h $20，按全表口径派生）；Sonnet 5 沿用通用 sonnet 分支标准价（$3/$15）。新增单测 `pricing_fable5_and_sonnet5` 对拍。费率数字来源为官方费率卡。
- **用量计费：「💲 费率表」只读弹层**。页头新增按钮，点击弹出居中只读费率表（7 个模型族 × 输入/输出/缓存写5m/写1h/读，$/1M token），方便随时核对计费口径。后端新命令 `usage::list_pricing` 用代表性模型 id 探测 `find_pricing` 生成表格——与实际计费共用单一真相源，改费率自动跟随。
  - 关键改动：`src-tauri/src/usage.rs`（Fable/Mythos 定价分支 + `list_pricing` + 单测）、`src-tauri/src/lib.rs`（注册命令）、`src/UsageView.tsx`（费率表按钮 + 弹层）、`src/App.css`（`.rates-*` 样式）。

## [0.9.13] - 2026-07-01

### 修复 / 优化
- **右上角 ↻ 刷新按钮：加转圈反馈 + 连带刷新当前视图**。原先点 ↻ 只是**无声**重拉了头部「N 个活动会话」计数，既没有任何视觉反馈、也没刷新你正在看的主体内容（会话监控页的最近会话 / 收藏夹 / 花费各自单独加载），所以点了像「没生效」。现在：① ↻ 图标点击后**持续旋转**（至少转 500ms，太快也看得见），刷新中按钮禁用防连点；② 在会话监控页时**连带重拉最近会话 + 收藏夹 + 花费**，看得见内容更新（3s 高频轮询仍走轻量路径，不把成本全量解析拉进轮询）。
  - 关键改动：`src/App.tsx`（新增 `manualRefresh` + `refreshing` 状态，↻ 按钮改用它）、`src/App.css`（`.refresh .spin` 旋转动画 + `cd-spin` keyframes）。

## [0.9.12] - 2026-06-26

### 新增 / 优化
- **自动更新升级为「弹窗 + 一键下载安装」（带进度条）**。原先只是顶部横幅提示「打开下载页」，需用户自己去 GitHub 找资产下载安装；现在发现新版会**自动弹出居中弹窗**（版本号 + 更新说明 + 三个按钮），Windows 用户点「⬇ 立即更新（下载并安装）」即可：
  - **真实进度条**：用 curl 把 GitHub release 的 `-setup.exe` 下到临时目录，前端按「已下字节 / 总字节」轮询画绿色进度条（不引重依赖，与项目全 curl 风格一致）；下完拉起 NSIS 安装程序（**每用户安装、无 UAC、装完可重启应用**）并退出本应用让其替换文件。
  - 按钮：`⬇ 立即更新` / `稍后`（本次会话不再弹）/ `忽略此版本`（永久，记 localStorage）；下载中可「取消」；失败退回「打开下载页手动安装」+ 重试。
  - **边界**：仅 Windows 走一键装（解析 release 资产里的 `-setup.exe`）；其它平台 / 无安装包资产时退回「打开下载页」。**无加密签名校验**（走 HTTPS + 自家 GitHub release，风险低；如需更强可后续上官方 `tauri-plugin-updater`，但需签名密钥 + 每发版生成 latest.json，较重）。
  - 关键改动：`src-tauri/src/lib.rs`（`check_for_update` 多解析 `-setup.exe` 资产直链/大小；新增 `start_update_download` / `update_download_progress`〔curl 子进程 + 轮询文件大小 + `try_wait` 探测成败〕/ `run_update_installer` / `quit_app`；`UpdateDownload` 托管状态）、`src/UpdateModal.tsx`（新弹窗组件，自管下载/进度/安装流程）、`src/App.tsx`（横幅换弹窗 + 检查逻辑）、`src/App.css`（`.um-*` 弹窗 + 进度条样式）。
  - ⚠️ 仅 **v0.9.12+** 用户能收到新弹窗；旧版仍是老横幅（无法回溯）。

## [0.9.11] - 2026-06-26

### 新增 / 优化
- **会话内容查看美化**。① **代码块语法高亮**：引入 `prism-react-renderer`（参考 claude-code-history-viewer 同款，React 19 兼容、同步、无全局 CSS 污染），围栏代码块带配色 + 顶部**语言标签 + 📋 复制按钮**，深/浅主题跟随 `<html data-theme>`；行内 `code` 改淡蓝药丸样式。② **对话气泡重做**：每条消息左侧**圆形头像**（🧑 蓝圈 / 🤖 绿圈），用户消息为软蓝卡片、Claude 答复直接落在轮次卡上（留更多阅读空间），轮次卡浮在画布上、圆角加大更透气。共用 `Markdown` 组件，故**内联预览（最近几条预览）/ 全文弹窗 / 记忆视图 / CLAUDE.md 编辑器**的代码块与排版一并受益。
- **会话全文查看：逐轮导航条**。全文弹窗底部居中新增「`‹ 上一轮 · 第 X / N 轮 · 下一轮 ›`」，点一下跳一个问答轮、自动滚动并高亮，免手滑；中间指示**跟随滚动实时更新**，跳转始终以「正在看的这轮」为基准。原右下角 ⇧/⇩（回顶/到底）保留。
  - **关键修复**：「下一轮」有时不生效——根因是跳转用 `block:"center"`（目标居中）但「当前轮」按视口顶部判定，居中后顶部显示的是上一轮，基准 +1 又跳回原轮。改为：逐轮跳转**顶部对齐**、用**导航游标 ref** 作基准（同步、连点也准）、程序化滚动期间**暂停滚动同步**、当前轮判定改**参考线法**（短轮次不误判）。
  - 关键改动：`src/Markdown.tsx`（`CodeBlock` 高亮组件 + code/pre override）、`src/SessionFullView.tsx`（头像气泡 + 逐轮导航 + 游标/滚动同步）、`src/App.tsx`（内联预览头像气泡）、`src/App.css`（`.cb-*` 代码块 / `.cd-avatar` 头像 / 气泡 / `.sf-turnnav` 导航条）、`package.json`（加 `prism-react-renderer`）。

## [0.9.10] - 2026-06-26

### 新增 / 优化
- **会话监控：「在此启动」→「⟳ 一键继续」（真正续上原会话）**。原按钮是在会话所在项目目录**新开**一个会话（和启动器选目录新开重复，价值不大）。现改为在原目录跑 `claude --resume <session_id>` **续上这条会话本身**——接着上次的上下文往下聊。复用启动器配置的代理 / 前置命令与 Windows Terminal 设置。**运行中的会话禁用「一键继续」**（该会话已在某终端打开，再 resume 会对同一 jsonl 开第二个 REPL）；无目录信息的会话也禁用。
- **会话监控：会话收藏夹**。每个会话行新增 `☆/★` 收藏开关；关机前把「还没聊完、下次想回来续」的会话加进收藏夹，会话监控页顶部「⭐ 收藏夹」分区（可折叠）集中列出，每条带「⟳ 一键继续」+「★ 取消收藏」，一键续上不必再翻找。收藏项实时标注**运行中**（禁续）与**会话记录已删除**（悬空项置灰，提示移除）。收藏存本机 `favorites.json`（launcher.json 同目录），只存续会话所需快照。
  - 关键改动：`src-tauri/src/lib.rs`（`spawn_claude` 加 `resume_id` 参数走三平台、新增 `launcher_resume` 命令含 session_id 字符集校验防注入、收藏夹 `Favorite`/`FavoriteView` + `favorites_list`/`favorites_add`/`favorites_remove`）、`src/App.tsx`（按钮改续会话 + 收藏开关 + 收藏夹分区 + `renderFavRow`）、`src/App.css`（`.rs-fav` / `.fav-*` 样式）。

## [0.9.9] - 2026-06-22

### 新增 / 优化
- **会话监控：会话全文查看 + 按问答对浏览 + 会话内搜索跳转 + 复制为 Markdown**。会话行展开后新增「📄 查看全文」按钮，弹出全文 modal：把整个会话按「🧑 用户问 → 🤖 Claude 答」**问答对**组织、完整展示（夹在中间的工具往返已剔除，只留真实对话）。长会话（几十上百轮）的导航参考 claude-code-history-viewer 的做法——**「全部 / 仅用户提问」模式切换**：仅用户提问模式只列你问过的提示词（紧凑清单），点任意一条即跳回全部视图并定位高亮到那一轮看回答，快速找到想看的地方；**顶部会话内搜索框**输入关键词即定位、`↑/↓`（或回车 / Shift+回车）在命中轮次间跳转并高亮；右下角**滚动到顶/底**浮动按钮，不必靠滚轮一路翻。窗口也放大到接近全屏（更宽更高，长内容看着不憋屈）。用户提问里调用 skill / 斜杠命令时（jsonl 会把整个 skill 文档展开进用户消息），**只显示命令名 + 参数**（`⌘ /schedule 你的指令`），剥掉注入的 skill 正文，不再一大坨——「仅用户提问」清单尤其清爽。顶部「📋 复制整会话」、每轮「📋 复制本轮」，复制成结构化 markdown（`# 标题` + `## 第 N 轮` + 角色标注）。后端 `read_session_full` 读完整对话（复用 `extract_msg_text` 干净提取），新组件 `src/SessionFullView.tsx`。
- **会话监控：会话全文检索**。顶部搜索框对**会话完整内容**（你问的 + Claude 答的，不只标题/最后一句 prompt）做后端检索，能搜到任意一次对话里聊过的关键词——不再受「只搜已加载的最近 40 个会话」限制。配**时间范围下拉**（近 1/2/3 周、近 3 月、全部，默认近 3 周）作性能旋钮，范围越小扫得越快；输入后 debounce 触发、带「搜索中」态与结果计数，无匹配给空状态提示。后端命令 `search_sessions` 按 mtime 过滤范围；匹配只认**真实对话文本**——逐行只取 user/assistant 消息、经 `extract_msg_text` 仅提 content 的 text 块（跳过工具调用/工具结果/思维链/各类元数据），避免把 JSON 结构、工具输出、文件内容误当命中（先整文件 contains 做廉价预筛、命中文件才逐行精确确认）。复用「按需触发、不进 3s 轮询」模式。
- **会话监控「按项目浏览」：一键全部展开 / 一键全部折叠**。项目分组标题行右侧新增两个按钮，一次性展开或折叠所有项目目录分组，免去逐个点。
- **会话监控「最近会话」：数量 5 → 15，分页每页 5 个**。最近会话区从固定显示 5 个扩到 15 个，分 3 页、每页 5 个，标题行右侧带「‹ 当前页/总页数 ›」翻页器；数据刷新导致当前页超界时自动回到有效页。
  - 关键改动：`src-tauri/src/lib.rs`（`search_sessions` 命令 + 提取 `build_recent_session` 共用）、`src/App.tsx`（后端检索 + 时间范围、`recentTop15` + 分页、一键展开折叠、区块标题栏）、`src/App.css`（`.rs-search` / `.rs-weeks` / `.rs-section-bar` / `.rs-pager` / `.rs-link-btn` 等）。

## [0.9.8] - 2026-06-18

### 新增
- **会话监控页：每个会话显示「文件大小」和「累计花费」**。会话行右侧新增两枚信息——记录文件大小（KB/MB）+ 该会话累计 token 花费（绿色高亮），鼠标悬停花费可看 assistant 消息条数与 token 总数；含无法定价模型的会话花费标 `+`（成本偏低估）。
  - **性能**：花费需全量解析所有 jsonl 的 token 用量（与「用量计费」页同源、复用 `build_report`），开销较大，故**不进 3s 轮询**——仅在进入会话页 / 点刷新时拉一次，避免拖慢监控页。文件大小则几乎零成本（扫文件时本就读 metadata）。
  - 关键改动：`src-tauri/src/lib.rs`（`RecentSession` 加 `size_bytes`）、`src-tauri/src/usage.rs`（新增 `list_session_costs` 命令，按 session_id 回精简成本）、`src/App.tsx`（会话行渲染 + 成本按需拉取）、`src/usageFormat.ts`（加 `fmtBytes`）。
- **会话监控页：单个会话删除（二次确认 + 高风险提示）**。每行新增 🗑 删除按钮，删除会话记录文件（jsonl）。
  - **防误触**：需点两次——第一次进入「确认删除」态（红色，4 秒后自动撤销），第二次才真删。
  - **高风险提示**：当会话「最后活跃 < 7 天」**且**「文件 > 1MB」时（近期还在用、内容多，误删损失大），确认态按钮变实心红 + 文案标「⚠️ 高风险，删除不可恢复」。
  - 运行中的会话禁止删除（避免删正在写入的文件）。删除为物理删除、不可恢复。
  - 关键改动：`src-tauri/src/lib.rs`（新增 `delete_session` 命令，路径校验防穿越）、`src/App.tsx`（删除按钮 + 二次确认状态机 + 高风险判定）。
- **定时开窗：补充官方云端 Routines 引导（免电脑在线的替代方案）**。本地定时开窗要求电脑到点在线；经实测确认，Anthropic 官方「Routines」可在云端按计划定时开窗、会触发账号的 5 小时窗口、全程无需本机运行。故在「定时开窗」面板底部新增一张引导卡片，说明该替代方案并提供「前往配置」按钮（跳转 `claude.ai/code/routines`，需 Pro/Max/Team 等订阅并启用 Claude Code on the web）。本地方案保留作兜底，二者按需二选一。
  - 引导卡片还带「📖 添加教程」按钮，点开弹出**居中教程弹层**，图文列出两种添加方式：① 网页 `claude.ai/code/routines` 新建（选 Daily + 本地时间，自动转换、无需手写 cron）；② CLI `/schedule` 一句话创建。
  - 关键改动：`src/WarmupScheduler.tsx`（引导卡片 + 教程弹层 + `openUrl` 跳转）、`src/App.css`（`.ws-routines` / `.ws-guide` 样式）。

## [0.9.7] - 2026-06-18

### 修复
- **单实例运行：不再能同时打开多个 ClaudeDeck**。此前重复双击图标 / 命令行再启动会开出多个互不相干的窗口（各自独立轮询、独立托盘图标），既费资源又混乱。现接入 Tauri 官方 `single-instance` 插件：第二次启动时不开新窗口，而是把已在运行的那个唤回前台并置顶（若已最小化到托盘也会重新显示）。正好契合本应用「关窗 / 开机自启都藏托盘」的特性——再次双击即等于「把后台那个叫出来」。
  - 关键改动文件：`src-tauri/src/lib.rs`（注册插件，回调复用 `show_main_window`）、`src-tauri/Cargo.toml`（加依赖）。
  - 验证：`cargo check` 通过；连续双击启动只保留一个窗口/一个托盘图标。

## [0.9.6] - 2026-06-15

### 修复
- **定时开窗：总开关默认关导致触发点全部不生效**。此前「定时开窗」面板的总开关默认停用，而单独勾选每个触发点看起来像已经开启，容易忽略上方还有个总开关——结果加好触发点却从不自动触发（只有「立即开窗一次」测试能成，因为它不查总开关）。
  - 添加**第一个**触发点时自动打开总开关，避免「加了触发点却忘开总开关」。
  - 总开关关着但已配置触发点时，列表上方显示醒目橙色警告条「⚠️ 定时已停用，所有触发点不会触发」，附「点此启用」按钮。

## [0.9.5] - 2026-06-15

### 新增
- **用量计费可视化图表**：「用量计费」页新增两张图，配合原有表格——表格看精确数值，图看趋势与占比。
  - **费用趋势柱状图**：嵌在「周期速览」表格上方，跟随顶部 日 / 周 / 月 切换联动（切换时图表和表格一起变）；蓝色渐变柱、网格线、悬浮显示该周期的费用 + token 数 + 消息条数；左旧右新，日最多 21 根 / 周 16 / 月 12。
  - **模型费用占比环形图**：与原有模型横条并排，环心显示总费用，右侧图例列出各模型的色块 + 名称 + 费用 + 占比。
  - 图表配色全部读取主题 CSS 变量，**深 / 浅主题自动跟随**；窄窗口下环形图与横条自动改为上下堆叠。
  - 技术：引入 Recharts 3.x（兼容 React 19）；新增 `src/UsageCharts.tsx`、`src/usageFormat.ts`（抽出共享格式化函数）。

## [0.9.4] - 2026-06-14

### 新增
- **定时开窗（自动开启 5 小时窗口）**：启动器页底部新增「⏰ 定时开窗」区。Claude 的 5 小时使用窗口从「发出第一条消息」起算，所以到点会自动跑一次 `claude -p`（headless 模式发一条极简消息→拿回复即退出，开销极小）来真正开启窗口——按你的作息排，比如 07:00 触发就把 7–12 点占成一个工作窗口。
  - **触发点用户自定义、数量不限**：每条 = 时间（`HH:MM`）+ 生效星期（每天 / 工作日 / 任意自选），可单独启停或删除；另有总开关。
  - **开机自启**（`tauri-plugin-autostart`）：自启时启动即隐藏到系统托盘后台运行，保证到点 app 在跑；带「立即开窗一次」测试按钮 + 上次开窗结果。
  - 开窗复用启动器里配置的代理「启动前命令」，并带 120s 超时；在用户主目录运行以避开新目录的信任询问。
  - 后端新增调度线程（每 30s 比对本地时间，按分钟去重）+ `schedule_*` 系列命令；配置存 `%APPDATA%\ClaudeDeck\schedule.json`。
  - 边界：5 小时窗口锚定「那一窗的第一条消息」，触发前已有活跃窗口则只落在旧窗口、不顺延；电脑关机时无法触发。
- **会话浏览器按项目分组 + 最近 5 个会话**：会话监控页改为两段式——顶部「⏱ 最近会话」列出全局最近 5 个会话（跨项目、按活跃时间倒序）；下方「📁 按项目浏览」按工作目录分组（组头显示项目名 + 会话数 + 目录路径，可折叠；含运行中会话的组置顶），不再把所有会话混在一起。

## [0.9.3] - 2026-06-13

### 新增
- **启动器：在 Windows Terminal 专属窗口开 tab**：开启后，从启动器 / 最近会话启动的所有 Claude 会话集中进一个专属「ClaudeDeck」WT 窗口的多个 tab（`wt -w ClaudeDeck new-tab`，没有就新建、已有就往里加），每个 tab 自动切到对应项目目录 + 注入启动器「启动前命令」里的代理 + 起 claude，与你其他 WT 窗口隔离——多会话不用再手动在终端窗口间来回切。默认开启；未装 WT / 调用失败时自动退回原来的独立窗口模式。
  - 代理命令用 PowerShell `-EncodedCommand`(base64) 传入，绕过 Windows Terminal 把命令里的 `;` 当分隔符的解析坑。
  - 后端 `spawn_claude` 加 WT 分支 + `launcher_set_use_wt` 命令；前端启动器加「在 Windows Terminal 中打开」开关。

## [0.9.2] - 2026-06-13

### 新增
- **检查更新（轻量提示）**：启动时静默查询 GitHub 最新 Release，发现新版本时在顶部弹出非侵入横幅——可**查看更新内容**（渲染 Release 说明）、**打开下载页**、或**忽略此版本**（同版本不再打扰）。通知设置面板新增「关于 / 检查更新」区，显示当前版本并可手动检查。
  - 便携版 exe、安装版、macOS 均覆盖（提示去下载页手动更新，不依赖原地自动安装）。
  - 后端 `check_for_update` 命令复用既有 curl 调用查 `releases/latest` API，朴素语义化版本比对（含 5 个单测）。
  - 说明：此功能从本版起生效，更早版本不会收到提示。

## [0.9.1] - 2026-06-13

### 改进
- **技能默认按添加日期（新→旧）排序**：最近添加的技能排最前；卡片右上角时间改为显示**添加时间**（与排序一致，消除「显示修改时间却按创建时间排」的视觉错乱），悬停可看「添加于… / 最近修改…」。
- **技能列表视图**：工具栏新增 网格 ▦ / 列表 ☰ 切换，列表视图单列紧凑（一行一个技能扫名称，点开看完整详情），技能多时更好找；选择记忆到本地。
- **一键复制技能名**：技能卡片操作区新增「📋 复制名」，点一下复制技能名到剪贴板。

## [0.9.0] - 2026-06-13

### 新增
- **会话监控升级为「最近会话」浏览器**：从原先只显示运行中会话的「状态灯列表」改为列出**历史会话**（数据源切到持久的 `~/.claude/projects/*/*.jsonl`，关机后仍在），解决多开会话「关机后忘了开过哪些、该去哪个目录重开、聊到哪了」。
  - 每条显示 **会话标题**（CC 自动生成的 aiTitle，缺失时用最后一次 prompt 兜底）· 项目目录 · 多久前活跃 · `运行中` 徽章（在跑的置顶）。
  - **点开看内容**：展开任一会话查看最后几条 user / Claude 对话消息（跳过纯工具往返，Markdown 渲染）。
  - **一键重开**：每行「▶ 在此启动」直接在该会话的原工作目录拉起 Claude（复用启动器配置，带代理 / 前置命令）。
  - 默认列最近 40 条 + 「加载更多」。
- 后端新增 `list_recent_sessions` / `read_session_tail` 命令：只读每个 jsonl 的头部（cwd）+ 尾部（标题 / 最后消息），不全量解析大文件。

## [0.8.4] - 2026-06-13

### 性能
- **会话扫描不再全量刷新进程表**：`list_sessions` 与后端通知线程原先每次轮询（前端 3s / 后端 2s）都调用 `System::new_all()` 全量刷新 CPU / 内存 / 磁盘 / 网络及所有进程的命令行，仅为给会话 pid 判活。改为只精刷会话声明的那几个 pid（`refresh_processes_specifics` + `ProcessesToUpdate::Some` + `ProcessRefreshKind::nothing()`），**首次启动卡顿消除，后台持续 CPU 占用大幅下降**。

### 改进
- 内部 curl 调用（环境探测 / 手机推送测试）在 Windows 上加 `CREATE_NO_WINDOW`，消除一闪而过的控制台黑窗（启动器拉起 claude 仍保留终端窗口）。

## [0.8.3] - 2026-06-11

### 新增
- **macOS 支持**：核心数据源（`~/.claude/`）与会话监控 / 记忆 / 技能 / 用量 / 通知本就跨平台；本次补齐 Windows 专属部分的 macOS 实现——
  - 启动器在 macOS 用 **Terminal.app**（osascript `do script`）新窗口 `cd` 到目录后起 claude。
  - 手机推送 hook 在 macOS 改用 **bash 脚本**（curl + perl，无 jq 依赖），与 Windows 的 PowerShell 版等价。
  - `curl` 可执行名、启动器默认前置命令、文案等按平台分支。
- **GitHub Actions 自动发版**：打 `v*` tag 触发，矩阵在 macOS（Apple Silicon）+ Windows runner 上分别构建，产出 dmg / exe / msi 并自动挂到 Release 草稿。macOS dmg 只能在 macOS 上构建（Tauri 限制），故走 CI 的 macOS runner。
- 新增 `docs/macos-build.md`（Mac 本机构建指南）。

### 说明
- macOS 版需在 macOS 上编译（CI 或 Mac 本机 `npm run tauri build`），Tauri 不支持从 Windows 交叉打包出 `.app` / `.dmg`。

## [0.8.2] - 2026-06-11

### 新增
- **技能删除（移入回收站）**：技能卡片新增「🗑 删除」按钮，删除会把整个技能目录移入回收站（`~/.claude/.claudedeck-trash/skills/`）而非物理删除。工具栏「🗑 回收站」可查看、**还原**（连同标签与备注一并恢复）或**彻底删除 / 清空**。
- **技能备注**：技能卡片新增「📝 备注」，可为每个技能写一句备注方便日后查找；备注独立存于 `~/.claude/.claudedeck-skill-notes.json`，不修改 SKILL.md。备注内容已纳入搜索（连同标签）。

### 改进
- **标签显示数量**：技能筛选标签栏每个标签（含「全部」「未标记」）旁显示该标签下的技能数量徽章。

## [0.8.1] - 2026-06-07

### 优化
- **用量计费分页**：周期速览（每页 10 行）与会话明细（每页 12 条）改为前端分页，去掉表格内部滚动条，整页只保留一条滚动条。小屏幕上可一眼看全当前页条目，不再需要在表格框内二次滚动；切换日 / 周 / 月或刷新数据时自动回到第 1 页，仅 1 页时分页控件自动隐藏。

## [0.8.0] - 2026-06-07

### 新增
- **用量计费**（新增「用量计费」标签）：统计每个会话的 token 消耗与等效 API 费用，按费用高→低排序，附置顶总计行；顶部为总费用 / 总 Token / 输入输出 / 缓存（读·写5m·写1h）概览卡片，以及按模型的费用分布条。
- **日 / 周 / 月 周期速览**：在用量计费页可切换查看每日 / 每周 / 每月的 token 消耗与费用，按本地时区分桶（跨午夜的会话正确归属当天）。

### 说明
- 费用为按 Anthropic 公开 API 价格的**估算**（内置费率表，离线可用）。缓存写入按 1 小时缓存 2×、5 分钟缓存 1.25× 分别计价，比按统一 1.25× 估算更贴近真实；订阅用户实际不按量计费，此处为等效 API 成本参考。
- 数据全部来自本机 `~/.claude/projects` 下的会话记录，去重口径为 `message.id + requestId`。

## [0.7.0] - 2026-06-07

### 新增
- **Claude 启动器**（新增「启动器」标签）：列出最近用过的工作目录（按最后打开时间倒序），双击或「启动」即在该目录开一个新的 Claude 会话；支持添加 / 移除目录、可选「启动前运行 PowerShell 命令」（如注入代理环境变量，仅作用于该终端）。配置独立存于 `%APPDATA%\ClaudeDeck\launcher.json`。
- **系统托盘常驻**：关闭窗口时最小化到托盘而非退出（可在通知设置里关掉，改回关窗即退出）；左键托盘图标唤回主窗口，右键菜单可显示主界面 / 退出。窗口隐藏后，桌面通知、提示音、会话监控继续在后台运行。

### 改进
- **技能可排序**：技能面板工具栏新增排序下拉——名称 A→Z / 添加日期（新→旧）/ 添加日期（旧→新）。
- **推送渠道可独立开关**：Bark 与 PushPlus 各有「启用」勾选框，即使两个渠道都已填好 key，也能只启用其中一个，按需单推。

## [0.6.0] - 2026-06-07

### 改进
- **两个推送渠道可同时启用**：Bark（iPhone）和 PushPlus（微信）不再二选一，两个都填就任务完成时同时推到两端，各自独立、互不影响。
- **通知设置面板 UI 优化**：面板加宽（240→340px），两个渠道各成一张卡片（标题 + 占满宽的输入框 + 独立测试按钮），分区更清晰。

## [0.5.0] - 2026-06-07

### 新增
- **多渠道手机推送**：手机推送新增 **PushPlus（微信）** 渠道，与 Bark（iPhone）并列；🔔 →「📱 手机推送」可下拉选渠道，输入提示随渠道切换。
- **渠道配置指南** `docs/push-channels.md`：含 Bark / PushPlus 配置步骤、PushPlus 实名认证（约 4 元）与「关闭服务号消息免打扰」等关键提示。

### 改进
- 测试推送内容带时间戳，避免 PushPlus「请勿频繁推送相同内容」（code 999）误报。

## [0.4.0] - 2026-06-07

### 新增
- **技能可视化面板**（新增「技能」标签）：卡片列出 `~/.claude/skills/` 下所有 skill（名字 + 描述），点击展开看 SKILL.md 全文（Markdown 渲染）。
- **文件结构树**：展开 skill 显示其目录组织（含 `references/` 子文件，带文件大小），一眼看清这个 skill 带了哪些附加资料。
- **标签管理**：给 skill 打 / 删标签（存应用独立文件，不侵入 SKILL.md），支持按标签 / 未标记筛选。
- **搜索 + 统计**：按名字 / 描述实时过滤，顶部显示技能数量。
- **快捷操作**：每张卡片可「📂 打开目录」（资源管理器中定位 skill），并显示最近更新时间。

## [0.3.0] - 2026-06-07

### 新增
- **记忆关系图**：`[[关联]]` 渲染成力导向图（自研 Fruchterman-Reingold 布局，无第三方依赖），节点按类型着色，悬停高亮邻居，点击跳回卡片。「卡片 / 关系图」可切换。
- **编辑回写**：记忆卡片、全局 `CLAUDE.md`、项目 `MEMORY.md` 索引均可在应用内编辑保存（mtime 冲突检测，防覆盖外部并发修改）。
- **删除 + 回收站**：卡片右上角删除按钮（二次确认）→ 移入应用回收站（`~/.claude/.claudedeck-trash/`，不污染 memory 目录）；回收站支持单项还原 / 彻底删除 / 一键清空。
- **MEMORY.md 索引查看**：项目记忆新增「📑 索引」入口，Markdown 渲染项目记忆总览，可编辑。
- **空目录清理**：删空的项目可见，并支持物理删除空 memory 目录（仅删空目录，绝不触碰会话 transcript）。

## [0.2.0] - 2026-06-06

### 新增
- **记忆可视化面板**（只读浏览）：「会话监控 / 记忆」标签切换；左侧项目栏（含全局 CLAUDE.md）；记忆按「用户画像 / 反馈偏好 / 项目状态 / 外部参考」分类成卡片；点击卡片展开完整正文；`[[关联]]` 链接点击高亮跳转。
- **Markdown 渲染**：全局 CLAUDE.md 与记忆正文以 Markdown 渲染（标题 / 列表 / 代码 / 表格 / 引用，支持 GFM）。
- **错误边界**：界面渲染异常时显示可恢复的降级页，不再整窗白屏。
- **运行环境探测**：未检测到 `~/.claude` 时给出友好提示，区分「没装 Claude Code」与「装了但没在跑会话」；缺少 `curl.exe` 时在手机推送区警告。

### 变更
- Cargo 包名由脚手架默认的 `tauri-app` 改为 `claudedeck`。

## [0.1.0] - 2026-06-06

### 新增
- **会话监控**：实时列出运行中的 Claude Code 会话（状态 / 项目 / PID / 运行时长 / 版本），疑似卡死判定。
- **桌面完成通知**：后端常驻线程检测「任务完成 / 等待输入」状态翻转，发系统弹窗 + 循环提示音（webview 切后台也不漏发）。
- **手机推送**：GUI 一键安装 Bark hook（iPhone），应用不开着也能收到通知。
- **免安装单 exe**：Windows 11 双击即用；注册 AUMID，纯净机也能正常弹 toast。
- 全新 app 图标与应用内 logo。

[0.6.0]: https://github.com/XueTianyu24/ClaudeDeck/compare/v0.5.0...v0.6.0
[0.5.0]: https://github.com/XueTianyu24/ClaudeDeck/compare/v0.4.0...v0.5.0
[0.4.0]: https://github.com/XueTianyu24/ClaudeDeck/compare/v0.3.0...v0.4.0
[0.3.0]: https://github.com/XueTianyu24/ClaudeDeck/compare/v0.2.0...v0.3.0
[0.2.0]: https://github.com/XueTianyu24/ClaudeDeck/compare/v0.1.0...v0.2.0
[0.1.0]: https://github.com/XueTianyu24/ClaudeDeck/releases/tag/v0.1.0
