//! 答模型的那几句（`data/<目录>/tool-results/<名字>.txt`）：读好、查过，照字段换字；工具结果带上给人看的那一句（[`Said`]，施工 I-344）。

use std::collections::HashMap;

use miyu_client::protocol::Template;
use miyu_client::tooltext::load;
use serde_json::{Value, json};

use super::human::{self, Said};

/// 读好、查过的答的话。
#[derive(Debug)]
pub struct Answers {
    templates: HashMap<&'static str, Template>,
    /// 给人看的那一句里 `{platform}` 换成的名字（[`human::platform`]）；不是平台驱动的那几句是空的。
    platform: Option<&'static str>,
}

impl Answers {
    /// 读包文件夹的数据目录 `data` 下 `dir/tool-results/` 里 `wanted` 那几句：读不成的交回（文件相对 `data/` 的位置、原因）。
    ///
    /// # Errors
    ///
    /// 读不成、写坏了、要了别的字段的那几份。
    pub fn load(
        data: &std::path::Path,
        dir: &str,
        wanted: &[(&'static str, &'static [&'static str])],
    ) -> Result<Answers, Vec<(String, String)>> {
        let mut answers = Answers::load_in(data, &format!("{dir}/tool-results"), wanted)?;
        answers.platform = human::platform(dir);
        Ok(answers)
    }

    /// 同 [`Answers::load`]，读的是 `data/<results>/` 下的（施工 Q-3：驱动的事实模板在 `<目录>/facts/`）。
    ///
    /// # Errors
    ///
    /// 读不成、写坏了、要了别的字段的那几份。
    pub fn load_in(
        data: &std::path::Path,
        results: &str,
        wanted: &[(&'static str, &'static [&'static str])],
    ) -> Result<Answers, Vec<(String, String)>> {
        let mut templates = HashMap::new();
        let mut broken = Vec::new();
        for (name, fields) in wanted {
            match load::text_in(data, results, name, fields) {
                Ok(template) => {
                    templates.insert(*name, template);
                }
                Err(error) => broken.push((format!("{results}/{name}.txt"), error.why)),
            }
        }
        match broken.is_empty() {
            true => Ok(Answers {
                templates,
                platform: None,
            }),
            false => Err(broken),
        }
    }

    /// 答的话 `name`，字段照 `fields` 换，`error` 照写：`tool.call` 回应的 `result`。
    ///
    /// # Panics
    ///
    /// `name` 不是 [`super::ToolSet::answers`] 里的、少了它要的字段：是 bug（名字、字段都写在驱动的代码里，测试走得到）。
    pub fn say(&self, name: &str, fields: &[(&str, &str)], error: bool) -> Value {
        let said = self.said(name, fields);
        self.result(self.text(name, fields), error, said.as_ref())
    }

    /// 答模型的那一句 `name`（字段 `fields`）对应的给人看的那一句（`toolset/human.rs` 的表）；不出的是空的。
    pub fn said(&self, name: &str, fields: &[(&str, &str)]) -> Option<Said> {
        Said::of(name, fields, self.platform)
    }

    /// 一段字 `text` 的工具结果，`error` 照写，带上给人看的那一句 `said`（空的不带）：几句拼成的结果照它造。
    pub fn result(&self, text: String, error: bool, said: Option<&Said>) -> Value {
        let mut result = json!({"blocks": [{"type": "text", "text": text}], "error": error});
        Said::put(said, &mut result);
        result
    }

    /// 那一句 `name` 的字，字段照 `fields` 换（施工 Q-3：事实的模板也照它换）。
    ///
    /// # Panics
    ///
    /// 同 [`Answers::say`]。
    pub fn text(&self, name: &str, fields: &[(&str, &str)]) -> String {
        let template = self.templates.get(name).expect("那一句在驱动报的名字里");
        load::say(template, fields)
    }
}
