//! 刷屏处理（施工 Q-5、I-359，设计 02 第一节第 7 条）：同一个人**他自己连着发**（别人插话不打断），两样有一样就算刷屏：
//!
//! - 话一样：同样的话 [`COUNT`] 次及以上，头一条到这一条在这个群设的时间窗以内。字照去掉首尾空白比；没有字的（只有图、表情）
//!   不算，也打断连着。
//! - 发得快：不看内容，平均 [`PACE`] 秒一条或者更快，连着 [`FAST`] 条。表情、语音这些没有字的也算。
//!   只有照片的一条放宽：一次选几张照片，QQ 拆成一张一条、一两秒里发完，不算进这 [`FAST`] 条，也不打断；连着 [`PHOTOS`] 条才算，
//!   照片和别的混着发的一起数（一张照片都没有的不看这一条）。戳一戳不是消息，不算。
//!
//! 刷屏了的：撤回多出来的那几条（头一条留着），禁言（这个群设的时长），记进管理记录（谁做的是刷屏处理），给会话记一句
//! `moderated`。不让 AI 另开一轮：认出来的那一条起只进聊天记录、不判也不开回合（施工 Q-5、I-348），它只看到那一句。
//!
//! 只在群管理在这个群生效的时候管（插件开着、这个群开了刷屏处理、她是管理员或群主）；发的人是群主、管理员的不管（禁不了）。她是
//! 不是管理员照问过的记一会儿（[`RANKED`]）：开了刷屏处理的群里一有人说话，不知道的、过期了的先另起任务问；认出刷屏时还不知道
//! 的，那一条照交给 im，问过了再办。

use std::collections::{HashMap, HashSet, VecDeque};
use std::path::PathBuf;
use std::sync::{Arc, Mutex, PoisonError};
use std::time::{Duration, Instant};

use miyu_im::chat::{Id, Link, MediaKind, Posted, Rank, To};
use miyu_im::driver::Gate;
use miyu_im::toolset::{NAME, clean};

use super::groups::Cached;
use super::records::{self, Action, By, Record};
use super::sync::spoken;
use crate::admin::{self, ID};

/// 同样的话连着发几次算刷屏（施工 I-359，2026-12-26 项目主人放宽到 4；原来 3）。
pub(crate) const COUNT: usize = 4;

/// 不看内容，连着发几条要看快慢（施工 I-359，2026-12-26 项目主人定）。
pub(crate) const FAST: usize = 5;

/// 有只发照片的在里面时，连着发几条要看快慢（施工 I-359，2026-12-26 项目主人定：照片也算，10 条）。
pub(crate) const PHOTOS: usize = 10;

/// 平均几秒一条或者更快算发得快（施工 I-359，同上：照人打字的极限和网络的延迟定的）。
const PACE: u32 = 2;

/// 问过她是不是管理员，记多久。
const RANKED: Duration = Duration::from_secs(600);

/// 一个人正连着发的同一句。
#[derive(Debug)]
struct Streak {
    /// 那一句（去掉首尾空白）。
    text: String,
    /// 头一条的时刻。
    first: Instant,
    /// 这几条的编号，照先后。
    messages: Vec<i64>,
}

/// 一个人发的一条，认刷屏要看的几样。
#[derive(Debug, Clone, Copy)]
pub(crate) struct Said<'a> {
    /// 字，照原样。
    pub text: &'a str,
    /// 编号。
    pub message: i64,
    /// 平台给的时刻，整数秒；没带的是 0。
    pub time: i64,
    /// 看快慢时算哪一种。
    pub kind: Kind,
}

/// 一条消息看快慢时算哪一种（模块的说明）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Kind {
    /// 有字的、表情、语音这些：[`FAST`] 条、[`PHOTOS`] 条两边都数。
    Said,
    /// 只有照片：只在 [`PHOTOS`] 条里数。
    Photo,
    /// 戳一戳：不数。
    Poke,
}

impl<'a> Said<'a> {
    /// 从收到的一条里取。
    fn of(posted: &'a Posted) -> Said<'a> {
        let media = &posted.segments.media;
        let photos = !media.is_empty()
            && media.iter().all(|media| media.kind == MediaKind::Image)
            && posted.segments.wordless();
        Said {
            text: &posted.text,
            message: posted.message_id,
            time: posted.time,
            kind: match (posted.poke.is_some(), photos) {
                (true, _) => Kind::Poke,
                (false, true) => Kind::Photo,
                (false, false) => Kind::Said,
            },
        }
    }
}

/// 最近发的一条，看快慢用。
#[derive(Debug, Clone, Copy)]
struct Recent {
    message: i64,
    time: i64,
    at: Instant,
    /// 只有照片。
    photo: bool,
}

impl Recent {
    /// 此刻 `now` 收到的 `said`。
    fn of(said: Said<'_>, now: Instant) -> Recent {
        Recent {
            message: said.message,
            time: said.time,
            at: now,
            photo: said.kind == Kind::Photo,
        }
    }

    /// 从 `self` 到 `last` 过了多久：照平台给的时刻算，断线重连补来的一批到得挤，照收到的时刻算会认错；有一头没带时刻的才照
    /// 收到的算。
    fn until(&self, last: &Recent) -> Duration {
        if self.time > 0 && last.time > 0 {
            return Duration::from_secs(u64::try_from(last.time - self.time).unwrap_or(0));
        }
        last.at.duration_since(self.at)
    }
}

/// 最近的 `N` 条，看快慢用。
#[derive(Debug, Default)]
struct Pace<const N: usize>(VecDeque<Recent>);

impl<const N: usize> Pace<N> {
    /// 又来了一条：够 `N` 条、平均 [`PACE`] 秒一条或者更快的，交回头一条以外的。
    fn push(&mut self, sent: Recent) -> Option<Vec<i64>> {
        if self.0.len() == N {
            self.0.pop_front();
        }
        self.0.push_back(sent);
        let gaps = u32::try_from(N - 1).unwrap_or(u32::MAX);
        let quick = self.0.len() == N
            && self.0.front()?.until(&sent) <= Duration::from_secs(u64::from(PACE * gaps));
        quick.then(|| self.0.iter().skip(1).map(|sent| sent.message).collect())
    }
}

/// 一个群里的一个人。
#[derive(Debug, Default)]
struct Talker {
    /// 正连着发的同一句；没有的是上一条没有字。
    streak: Option<Streak>,
    /// 照片以外的最近几条。
    said: Pace<FAST>,
    /// 连照片在内的最近几条。
    all: Pace<PHOTOS>,
    /// 上一条还在刷屏：接着刷的只撤回，不再禁一次。
    flooding: bool,
}

/// 刷屏了要做的。
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Flood {
    /// 要撤回的那几条（头一条以外的）。
    pub recall: Vec<i64>,
    /// 这一条起才算刷屏：要禁言、记录、告诉她；再往后的只撤回。
    pub fresh: bool,
}

/// 每个群每个人最近发的（纯逻辑）。
#[derive(Debug, Default)]
pub(crate) struct Talkers(HashMap<(Id, Id), Talker>);

impl Talkers {
    /// 群 `group` 里 `user` 发了 `said`（此刻 `now`，同样的话的时间窗 `window`）：算刷屏的交回要做的。
    pub(crate) fn seen(
        &mut self,
        (group, user): (Id, Id),
        said: Said<'_>,
        now: Instant,
        window: Duration,
    ) -> Option<Flood> {
        let talker = self.0.entry((group, user)).or_default();
        let same = talker.same(said.text.trim(), said.message, now, window);
        let still = talker.still(said, now);
        let fast = talker.fast(said, now);
        if same.is_none() && fast.is_none() {
            // 照片、戳一戳接得紧的，说明不了他停下来了。
            talker.flooding &= said.kind != Kind::Said && still;
            return None;
        }
        let fresh = !std::mem::replace(&mut talker.flooding, true);
        // 两样同时到的，同样的那几条是最近的几条，发得快的那一份里都有。
        let recall = fast
            .or(same)
            .filter(|_| fresh)
            .unwrap_or_else(|| vec![said.message]);
        Some(Flood { recall, fresh })
    }
}

impl Talker {
    /// 又发了一条，去掉首尾空白是 `text`：同样的话到了 [`COUNT`] 次的，交回头一条以外的。
    fn same(
        &mut self,
        text: &str,
        message: i64,
        now: Instant,
        window: Duration,
    ) -> Option<Vec<i64>> {
        if text.is_empty() {
            self.streak = None;
            return None;
        }
        let streak = self
            .streak
            .take()
            .filter(|streak| streak.text == text && now.duration_since(streak.first) <= window)
            .unwrap_or_else(|| Streak {
                text: text.to_string(),
                first: now,
                messages: Vec::new(),
            });
        let streak = self.streak.insert(streak);
        streak.messages.push(message);
        (streak.messages.len() >= COUNT).then(|| streak.messages[1..].to_vec())
    }

    /// 又发了一条，看快慢：够数又够快的，交回头一条以外的。两边都够的照连照片在内的那一份，它长。
    fn fast(&mut self, said: Said<'_>, now: Instant) -> Option<Vec<i64>> {
        let sent = Recent::of(said, now);
        let few = (said.kind == Kind::Said).then(|| self.said.push(sent));
        let many = (said.kind != Kind::Poke).then(|| self.all.push(sent));
        // 一张照片都没有的，只看 [`FAST`] 条那一边：说几句停一停的不算。
        let photos = self.all.0.iter().any(|sent| sent.photo);
        many.flatten().filter(|_| photos).or(few.flatten())
    }

    /// 这一条是不是接着上一条发的：隔得不超过 [`PACE`] 秒。
    fn still(&self, said: Said<'_>, now: Instant) -> bool {
        let sent = Recent::of(said, now);
        self.all
            .0
            .back()
            .is_some_and(|before| before.until(&sent) <= Duration::from_secs(u64::from(PACE)))
    }
}

/// 一条连接上的刷屏处理：连着发的、按群的设置、她是不是管理员。
pub(crate) struct Spamming {
    gate: Arc<Gate>,
    link: Arc<dyn Link>,
    talkers: Talkers,
    groups: Cached,
    /// 群号 → （她是不是管理员，问到的时刻）。另起的任务问过了写回来。
    ranked: Arc<Mutex<HashMap<Id, (bool, Instant)>>>,
    /// 正在问的群。
    asking: Arc<Mutex<HashSet<Id>>>,
}

impl Spamming {
    /// 经这条连接 `link` 办的一份。
    pub(crate) fn new(gate: &Arc<Gate>, link: &Arc<dyn Link>) -> Spamming {
        Spamming {
            gate: Arc::clone(gate),
            link: Arc::clone(link),
            talkers: Talkers::default(),
            groups: Cached::default(),
            ranked: Arc::default(),
            asking: Arc::default(),
        }
    }

    /// 群 `group` 里的一条 `posted`：刷屏了的另起任务办（模块的说明）；交回这一条是否按正常群消息处理（她是管理员、这一条
    /// 算刷屏的返回 `false`，由连接层改为 `Event::Backfilled` 只进聊天记录）。
    pub(crate) fn seen(&mut self, group: Id, posted: &Posted) -> bool {
        if posted.user == posted.bot
            || matches!(posted.rank, Some(Rank::Owner | Rank::Admin))
            || !self.gate.active(ID, &posted.bot, To::Group(group.clone()))
        {
            return true;
        }
        let spam = self.groups.group(self.gate.store(), group.clone()).spam;
        if !spam.on {
            return true;
        }
        self.ask_rank(posted.bot.clone(), group.clone());
        let Some(flood) = self.talkers.seen(
            (group.clone(), posted.user.clone()),
            Said::of(posted),
            Instant::now(),
            Duration::from_secs(spam.window),
        ) else {
            return true;
        };
        let known = self
            .ranked
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .get(&group)
            .filter(|(_, at)| at.elapsed() < RANKED)
            .map(|(admin, _)| *admin);
        if known == Some(false) {
            return true;
        }
        let job = Job {
            gate: Arc::clone(&self.gate),
            link: Arc::clone(&self.link),
            ranked: Arc::clone(&self.ranked),
            store: self.gate.store().to_path_buf(),
        };
        let (who, user) = (posted.name.clone(), posted.user.clone());
        let bot = posted.bot.clone();
        tokio::spawn(async move {
            job.handled((bot, group), (user, who), flood, spam.mute)
                .await
        });
        known != Some(true)
    }
}

impl Spamming {
    /// 她在群 `group` 里是不是管理员还不知道、记的过期了的，另起任务问一次（同一个群问着的不再问）：认出刷屏时一般已经
    /// 知道，那一条照它定交不交给 im。
    fn ask_rank(&self, bot: Id, group: Id) {
        {
            let mut ranked = self.ranked.lock().unwrap_or_else(PoisonError::into_inner);
            let fresh = ranked
                .get(&group)
                .is_some_and(|(_, at)| at.elapsed() < RANKED);
            if fresh
                || !self
                    .asking
                    .lock()
                    .unwrap_or_else(PoisonError::into_inner)
                    .insert(group.clone())
            {
                return;
            }
            ranked.remove(&group);
        }
        let (link, ranked, asking) = (
            Arc::clone(&self.link),
            Arc::clone(&self.ranked),
            Arc::clone(&self.asking),
        );
        tokio::spawn(async move {
            if let Ok(admin) = admin::admin_here(link.as_ref(), &group, &bot).await {
                ranked
                    .lock()
                    .unwrap_or_else(PoisonError::into_inner)
                    .insert(group.clone(), (admin, Instant::now()));
            }
            asking
                .lock()
                .unwrap_or_else(PoisonError::into_inner)
                .remove(&group);
        });
    }
}

/// 另起任务办一次刷屏要的几样。
struct Job {
    gate: Arc<Gate>,
    link: Arc<dyn Link>,
    ranked: Arc<Mutex<HashMap<Id, (bool, Instant)>>>,
    store: PathBuf,
}

impl Job {
    /// 她在群里是管理员才办：撤回多出来的；刚算上刷屏的禁言 `mute` 秒，成了的记进管理记录、告诉她。
    async fn handled(
        &self,
        (bot, group): (Id, Id),
        (user, name): (Id, Option<String>),
        flood: Flood,
        mute: u64,
    ) {
        let admin = matches!(
            admin::admin_here(self.link.as_ref(), &group, &bot).await,
            Ok(true)
        );
        self.ranked
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .insert(group.clone(), (admin, Instant::now()));
        if !admin {
            return;
        }
        let to = To::Group(group.clone());
        for message in &flood.recall {
            if let Err(error) = self.link.recall(&to, &message.to_string()).await {
                tracing::warn!(target: miyu_im::TARGET, group = %group, error = ?error, "flood message not recalled");
            }
        }
        if !flood.fresh {
            return;
        }
        // 撤回成了、禁言没成的记一行（施工 I-17：以前悄悄放过）。
        if let Err(error) = self.link.mute(&group, &user, mute).await {
            tracing::warn!(target: miyu_im::TARGET, group = %group, user = %user, error = ?error, "flood sender not muted");
            return;
        }
        let config = self.gate.config().borrow().clone();
        let name = name.and_then(|name| clean(&name, NAME));
        if admin::recording(&config) {
            let record = Record {
                at: records::now(),
                action: Action::Mute,
                user: user.clone(),
                name: name.clone(),
                by: By::Spam,
                seconds: Some(mute),
                reason: None,
                block: false,
                verdict: None,
                comment: None,
            };
            records::append(
                self.store.clone(),
                group.clone(),
                record,
                admin::keep(&config),
            )
            .await;
        }
        let who = name.unwrap_or_else(|| user.to_string());
        let duration = spoken(mute);
        let fields = [("who", who.as_str()), ("duration", &duration)];
        self.gate
            .note((bot, To::Group(group)), "moderated", "spam-muted", &fields)
            .await;
    }
}

#[cfg(test)]
mod tests;
