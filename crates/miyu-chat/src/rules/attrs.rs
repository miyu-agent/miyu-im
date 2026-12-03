//! 规则能设的属性（`docs/blueprint/chat.md` 第一条「对外的样子」那张属性表，`internal/designs/18-通讯平台.md` 第四节）：名字和
//! 类型。拼错的名字找离得最近的那一个，和配置共用 `miyu_config::problem::nearest`（施工 O-12）。
//!
//! 能照配置清单的类型认的，用 [`Kind`]，读和查都照配置（`miyu_config::parse::read`、[`Kind::check`]），原因码一样；配置清单
//! 没有的三种写法（限流、睡眠、管理员的身份）在 [`super::forms`] 里认（施工时定的第 3 条）。群聊内核自带的参数是几张表，
//! 声明在 `params/items.rs`，读法在 `rules/tables.rs`（第八条，施工 O-15）；插件自己的参数随插件那一步加。

use miyu_config::problem::Code;
use miyu_config::{Kind, Value};
use toml_edit::Value as TomlValue;

use super::forms;

#[cfg(test)]
mod tests;

/// 线路规程的几种（`18-通讯平台.md` 第七节）。
const DISCIPLINES: &[&str] = &["every-message", "when-called", "chatty", "wake"];

/// 使用限制的一条线：token 数，一万亿以内。
const LIMIT: Kind = Kind::Int {
    min: 1,
    max: 1_000_000_000_000,
};

/// 一项属性的写法。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Form {
    /// 配置清单的一种类型。
    Kind(Kind),
    /// 限流：字，照 [`forms::rate`]。
    Rate,
    /// 睡眠：字，照 [`forms::sleep`]。
    Sleep,
    /// 管理员：字的列表，每一个照 [`forms::manager`]。
    Managers,
}

/// 规则能设的属性：名字和写法，照属性表的先后。
pub(super) const ATTRS: &[(&str, Form)] = &[
    ("persona", Form::Kind(Kind::Name)),
    ("preset", Form::Kind(Kind::Name)),
    ("discipline", Form::Kind(Kind::Option(DISCIPLINES))),
    ("allow", Form::Kind(Kind::Bool)),
    ("keywords", Form::Kind(Kind::List(&Kind::Text { max: 64 }))),
    ("rate", Form::Rate),
    ("parallel", Form::Kind(Kind::Int { min: 0, max: 16 })),
    ("sleep", Form::Sleep),
    ("managers", Form::Managers),
    ("show_ids", Form::Kind(Kind::Bool)),
    ("workspace", Form::Kind(Kind::Text { max: 4096 })),
    ("extra_prompt", Form::Kind(Kind::Lines { max: 2000 })),
    ("recent", Form::Kind(Kind::Int { min: 1, max: 1000 })),
    ("model", Form::Kind(Kind::Reference)),
    // 看图的模型（施工 I-224，核心 VM-1）：桥照它经 `session.configure` 的 `vision` 钉到这个场所的会话上；没写的跟着 `models.vision`。
    ("vision", Form::Kind(Kind::Reference)),
    // 会话的上下文上限，token 数（施工 I-189，核心 CTX-1）：桥照它经 `session.configure` 设到这个场所的会话上；没写的照模型的窗口。
    // 够不够由核心照会话这时的模型判（太小的回 `data.min`）。
    (
        "context",
        Form::Kind(Kind::Int {
            min: 1,
            max: 100_000_000,
        }),
    ),
    // 白名单成员的私聊忽略限流、忽略睡眠（施工 I-7 中三下一）：桥照它们管；没写的是忽略。
    ("ignore_rate", Form::Kind(Kind::Bool)),
    ("ignore_sleep", Form::Kind(Kind::Bool)),
    // 关不关沙盒（施工 I-287，核心 SEC-10）：桥找到会话时照它报；没写的是关。
    ("sandbox", Form::Kind(Kind::Bool)),
    // 时不时看一眼（im 设计 05、施工 I-89）：桥照它给名单里的群排定时；没写的是不看。
    ("glance", Form::Kind(Kind::Bool)),
    // 她没定下一次时多久看一眼，分钟（施工 I-114，项目主人 11-02）：没写的照桥的出厂（`glance_seconds`）。最多一周。
    (
        "glance_minutes",
        Form::Kind(Kind::Int { min: 1, max: 10080 }),
    ),
    // 看一眼那一轮最多交几条没回的新消息（施工 I-175，项目主人 11-05）：没写的照桥的出厂（`glance_records`，64）。核心的
    // `session.respond` 一次最多 64 条。
    ("glance_records", Form::Kind(Kind::Int { min: 1, max: 64 })),
    // 会话的说话方式（施工 I-140，原来 I-139 的开关 `brief`）：写了的，群里每开一轮都带一块事实；没写的不带（桥照它管）。
    ("style_note", Form::Kind(Kind::Lines { max: 500 })),
    // 看一眼时的额外提示词（施工 I-196，设计 12 第 2 条）。
    ("glance_note", Form::Kind(Kind::Lines { max: 500 })),
    // 使用限制（im 设计 08，施工 I-135）：这个会话最近 5 小时、7 天、30 天最多用多少 token；没写的不限。
    ("limit_5h", Form::Kind(LIMIT)),
    ("limit_week", Form::Kind(LIMIT)),
    ("limit_month", Form::Kind(LIMIT)),
    // 确认主动回复后贴哪个表情（施工 I-7 中三下二）：平台的表情编号，`off` 是不贴；没写的照桥的出厂。
    ("reaction", Form::Kind(Kind::Text { max: 32 })),
];

/// 照名字找一项属性：交回表里的名字（活得和程序一样长，结果的键用它）和写法。
pub(super) fn find(name: &str) -> Option<(&'static str, Form)> {
    ATTRS.iter().copied().find(|(known, _)| *known == name)
}

impl Form {
    /// 照这种写法读一个 TOML 的值，读出来的过一遍校验。限流、睡眠照原文收成字，管理员收成字的列表（[`super::forms`] 的
    /// 模块注释说为什么不换形状）。
    ///
    /// # Errors
    ///
    /// 写成了别的类型 `wrong_type`；别的照 [`Kind::check`] 和 [`super::forms`] 的原因码。
    pub(super) fn read(self, value: &TomlValue) -> Result<Value, Code> {
        match self {
            Form::Kind(kind) => {
                let value = miyu_config::parse::read(kind, value).ok_or(Code::WrongType)?;
                kind.check(&value)?;
                Ok(value)
            }
            Form::Rate => checked_text(value, forms::rate),
            Form::Sleep => checked_text(value, forms::sleep),
            Form::Managers => value
                .as_array()
                .ok_or(Code::WrongType)?
                .iter()
                .map(|value| checked_text(value, forms::manager))
                .collect::<Result<Vec<_>, _>>()
                .map(|values| Value::List(values.into())),
        }
    }
}

/// 一个写成字的值，照 `check` 查过收成字。不是字的 `wrong_type`。
fn checked_text(value: &TomlValue, check: fn(&str) -> Result<(), Code>) -> Result<Value, Code> {
    let text = value.as_str().ok_or(Code::WrongType)?;
    check(text)?;
    Ok(Value::Text(text.to_string().into()))
}
