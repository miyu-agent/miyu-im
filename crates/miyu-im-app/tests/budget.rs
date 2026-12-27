//! 桥的工具面预算（`internal/designs/10-自带软件.md` 第九节，施工 O-26、O-31、O-33）：`im/data/onebot/tools/` 下的说明加起来（施工 T-1 到 T-4 起都是驱动交的）
//! 不超过 [`BUDGET`] 字节。
//!
//! 照基础系统、记忆的办法：2026-10-09 照开发网关的 `deepseek-v4.1-flash` 量，十六件（基础系统十五件加
//! `skip_reply`）一起时 `skip_reply` 的边际份量 70 个 token，说明 249 字节，预算 280 字节。施工 O-31 加 `recall`、`mute`、`poke`
//! （2026-10-10 同一个端点、同一个办法）：十九件一起时四件的边际份量 70、36、80、46，合计 232 个 token、825 字节；预算是实测加
//! 一成，255 个 token，合 910 字节。施工 O-33 加 `fetch_media`（2026-10-11 同一个端点、同一个办法）：二十件一起时边际份量 114，
//! 五件合计 346 个 token、1206 字节；预算是实测加一成，381 个 token，合 1327 字节。施工 O-48 给 `recall`、`mute` 加参数（2026-10-17
//! 同一个端点、同一个办法，二十三件一起）：五件合计 380 个 token、1302 字节，还在预算里。施工 O-54 加 `avatar`、
//! `members`（2026-10-17 同一个端点、同一个办法，二十五件一起）：边际份量 84、55，七件合计 519 个 token、1795 字节；预算是实测
//! 加一成，571 个 token，合 1974 字节。施工 O-55 加 `mention`（二十六件一起）：边际份量 66，八件合计 585 个 token、2026 字节；
//! 预算 643 个 token，合 2228 字节。施工 O-56 加 `chat_send`（二十七件一起）：边际份量 86，九件合计 671 个 token、2294 字节；
//! 预算 738 个 token，合 2523 字节。施工 Q-2 加 `kick`、给 `mute` 加 `reason`（2026-10-20 同一个端点、同一个办法，驱动的十件一起）：
//! 边际份量 101、115（`mute` 原来 95），十件合计 1002 个 token、2762 字节；预算是实测加一成，1102 个 token，合 3038 字节。施工 Q-4
//! 加 `moderation_log`（同一个端点、同一个办法，十一件一起）：第一稿 124，说明删到一句、参数不写说明以后 96；十一件合计 1098 个
//! token、3071 字节，预算是实测加一成，1208 个 token，合 3378 字节。施工 I-12 工具名统一加 `qq_`（2026-10-20 项目主人定；`chat_send`
//! 改回 `qq_send`）：十一件合计 1115 个 token（多 17），说明字节不变；同一张加 `qq_contacts`、`qq_group_files`、`qq_react`（边际
//! 89、90、89），十四件合计 1383 个 token、3920 字节（I-17 补参数以后 1508、4292，还在预算以内），预算是实测加一成，1521 个 token，合 4312 字节。施工 I-20 踢人去掉 `confirm`、加 `qq_activity_ranking`（2026-10-21 项目主人定要做；边际 88，`qq_kick` 131）：十五件合计 1587 个 token、4514 字节，超了；照 `docs/工具说明怎么写.md` 改短以后 1415 个 token、3914 字节，预算不动。施工 I-31 加 `qq_quote`（2026-10-23 同一个端点、同一个办法，十六件一起）：边际 58，说明合计 4100 字节，还在预算以内。施工 I-32 给 `qq_poke` 加 `user`：多 13，说明合计 4139 字节。施工 I-36 加 `qq_set_card`（十七件一起）：边际 54，第一稿超了预算，改短以后说明合计 4301 字节。施工 I-37 加 `qq_notices`（十八件一起，边际 30），禁言、踢人的 `reason` 不写说明、一句改短，合计 4307 字节。施工 C-1 下加 `qq_chat_history`（十九件一起，边际 80）超了 266 字节，照写法把调用以后才用得上的挪进结果、`limit` 不给，合计 4294 字节。加工具、改说明超了，重新量过
//! 再改这里和设计。
//!
//! 施工 I-130 加 `qq_send_file`（2026-11-04，二十一件一起，边际 52，经 opencode Console Go 量）：照文件数合计 4476 字节、超了；项目主人
//! 定门禁照模型收到的紧凑 JSON 数（文件里的换行、缩进 210 字节到不了模型），合计 4266，预算不动，别的说明不改。
//!
//! Telegram 的工具另算一份预算（施工 I-183 下下）：核心照名字前缀只给那个平台的群和私聊，一个场所会话的工具面上只有一套。2026-11-10 经
//! 开发网关的 `deepseek-v4.1-flash` 照同一个办法量，七件合计 677 个 token、1384 字节（同一刻 QQ 的二十一件 1626）；预算
//! 是实测加一成，745 个 token，合 1522 字节。施工 I-185 下上加 `tg_recall`、`tg_react`（边际 55、67，九件合计 799 个 token、1746
//! 字节）：项目主人 11-10 定 Telegram 的预算和 QQ 的一样（[`TG_BUDGET`] 就是 [`BUDGET`]）：一个场所会话只看得到一个平台的那一套。
//!
//! 施工 I-206 加 `qq_token_usage`、`tg_token_usage`（项目主人 2026-11-11 定：这是点名要的新能力，预算照这一件的实测加上，别的不动）：
//! 说明 200 字节（经 opencode Console Go 的 `deepseek-v4.1-flash` 量，QQ 的二十二件一起时边际 67 个 token），预算从 4312 加到 4512。
//!
//! 设计 13（项目主人 2026-11-11 定：终端里用的 im 工具多一组「发到哪」，预算照量出来的加）：施工 I-218 给查看那四件加 `group`、`private`，
//! 合计 4670 字节，预算从 4512 加到 4680。施工 I-219 给发文件、群文件、管理记录、用量和排行加 `group`（发文件另有 `private`），合计 4834
//! 字节，预算加到 4840。施工 I-220 给 Telegram 的四件加 `group`（查聊天记录、发文件另有 `private`），Telegram 那一套合计在同一个预算（4840）以内，不加。
//!
//! 施工 I-264 给 `qq_fetch_media` 补一句「转发里的也算」（项目主人 2026-11-20 定：AI 从不去取合并转发里的图，说明照改，预算加 30 字节）：
//! 经开发网关的 `deepseek-v4.1-flash` 量，二十二件一起时边际 90 → 100，说明合计 4867 字节，预算从 4840 加到 4870。
//!
//! 施工 I-278 给 `qq_poke` 加 `end`、说明补一句「戳完结束这一轮」（项目主人 2026-12-01 定：照表情包默认只戳一戳；预算放宽、别的说明不改）：
//! 经开发网关的 `deepseek-v4.1-flash` 量，二十二件一起时边际 56 → 73，合计 1878 个 token；说明合计 4924 字节，预算从 4870 加到 4930。

use std::path::Path;

/// 预算：字节，照模型收到的紧凑 JSON 数（施工 I-130 起；原来数文件，回车不算）。12-08 Gemini 给发消息加 `quote`、`mentions` 时从 4930
/// 加到 5010（项目主人 12-08 定保留）；施工 I-334（设计 15）撤了那两个参数、`qq_send` 并进 `qq_send_file`、加 `request`、`files`，
/// 说明合计 4954 字节（模型那边二十一件 1851 个 token，比改之前的二十二件少 28），预算照旧。施工 I-357 加 `qq_unblock`（2026-12-23
/// 项目主人定要做），说明合计 5131 字节，预算加到 5140。施工 I-360 给 `qq_unblock` 加
/// `query`、`page`，给 `qq_moderation_log` 加 `page`（2026-12-27 项目主人要能查找、能翻页），说明合计 5211 字节，预算加到 5220。
const BUDGET: usize = 5220;

/// Telegram 的工具的预算：字节，同 [`BUDGET`] 的数法，数也一样（施工 I-185 下上，项目主人 11-10 定）。
const TG_BUDGET: usize = BUDGET;

/// Telegram 的工具：一件一份说明。
const TG_TOOLS: [&str; 10] = [
    "tg_activity_ranking",
    "tg_chat_history",
    "tg_glance",
    "tg_mention",
    "tg_quote",
    "tg_react",
    "tg_recall",
    "tg_send",
    "tg_skip_reply",
    "tg_token_usage",
];

/// Discord 的工具的预算：字节，同 [`BUDGET`] 的数法，数也一样（施工 I-310，设计 14 第 3.5 节）。
const DC_BUDGET: usize = BUDGET;

/// Discord 的工具：一件一份说明（说话、记录八件；撤回、贴表情、传文件随后面的步子加）。
const DC_TOOLS: [&str; 10] = [
    "dc_activity_ranking",
    "dc_chat_history",
    "dc_glance",
    "dc_mention",
    "dc_quote",
    "dc_react",
    "dc_recall",
    "dc_send",
    "dc_skip_reply",
    "dc_token_usage",
];

/// 桥的工具：一件一份说明。
const TOOLS: [&str; 22] = [
    "qq_activity_ranking",
    "qq_avatar",
    "qq_chat_history",
    "qq_contacts",
    "qq_fetch_media",
    "qq_glance",
    "qq_group_files",
    "qq_kick",
    "qq_members",
    "qq_mention",
    "qq_moderation_log",
    "qq_mute",
    "qq_notices",
    "qq_poke",
    "qq_quote",
    "qq_react",
    "qq_recall",
    "qq_send",
    "qq_set_card",
    "qq_skip_reply",
    "qq_token_usage",
    "qq_unblock",
];

#[test]
fn the_bridge_tool_face_stays_within_its_budget() {
    // 施工 T-1 到 T-4 起都是驱动交的（`onebot/tools/`）：工具面是桥交的整套。
    let (total, names) = face("onebot/tools");
    assert_eq!(names, TOOLS, "一件工具一份说明");
    assert!(total <= BUDGET, "说明合计 {total} 字节，超过预算 {BUDGET}");
}

#[test]
fn the_telegram_tool_face_stays_within_its_budget() {
    let (total, names) = face("telegram/tools");
    assert_eq!(names, TG_TOOLS, "一件工具一份说明");
    assert!(
        total <= TG_BUDGET,
        "说明合计 {total} 字节，超过预算 {TG_BUDGET}"
    );
}

#[test]
fn the_discord_tool_face_stays_within_its_budget() {
    let (total, names) = face("discord/tools");
    assert_eq!(names, DC_TOOLS, "一件工具一份说明");
    assert!(
        total <= DC_BUDGET,
        "说明合计 {total} 字节，超过预算 {DC_BUDGET}"
    );
}

/// 包文件夹 `data/` 下 `dir` 里的说明：合计多少字节（照模型收到的数），有哪几件（排好）。
fn face(dir: &str) -> (usize, Vec<String>) {
    let data = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../im/data");
    let mut total = 0;
    let mut names = Vec::new();
    for entry in std::fs::read_dir(data.join(dir)).expect("读得了工具说明的目录") {
        let path = entry.expect("读得了目录项").path();
        // 照模型收到的数（施工 I-130，2026-11-04 项目主人定）：im 读说明时解析 JSON 再交核心，文件里的换行、缩进到不了模型，
        // 紧凑地写出来再数。
        let bytes = std::fs::read(&path).expect("读得了说明");
        let spec: serde_json::Value = serde_json::from_slice(&bytes).expect("说明是 JSON");
        total += serde_json::to_string(&spec).expect("写得出来").len();
        names.push(
            path.file_stem()
                .expect("有名字")
                .to_string_lossy()
                .into_owned(),
        );
    }
    names.sort();
    (total, names)
}
