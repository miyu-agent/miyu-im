// Discord 的几块（施工 I-308，设计 14 第 3.1 节）：新建连接查的结果、连接设置里读消息内容那一行、邀请链接。代理那一格照 Telegram 的
// （telegram.js 的 proxyControl）。
//
// - 查的结果：宿主照 `GET /users/@me`、`GET /applications/@me` 答的 `{bot, name, username, content, guilds}`，`content` 是后台开没开
//   读消息内容（Message Content Intent），`guilds` 是在几个服务器里。
// - 读消息内容没开：频道里只收得到 @ 它的消息；开的三步在开发者后台。
import { element, icon, say } from '../../shell/i18n.js';
import { copy } from '../../shell/dialog.js';

/** 邀请链接要的权限（位号照 https://docs.discord.com/developers/topics/permissions 核对过），位或：
 *  - 1 << 10 VIEW_CHANNEL：看频道
 *  - 1 << 11 SEND_MESSAGES：发消息
 *  - 1 << 38 SEND_MESSAGES_IN_THREADS：在子区里发消息
 *  - 1 << 16 READ_MESSAGE_HISTORY：读消息历史
 *  - 1 << 6 ADD_REACTIONS：贴表情
 *  - 1 << 15 ATTACH_FILES：传文件
 *  - 1 << 13 MANAGE_MESSAGES：管理消息（撤回别人的）
 *  超出 2^32，用 BigInt 算。 */
export const INVITE_PERMISSIONS = [10n, 11n, 38n, 16n, 6n, 15n, 13n].reduce((all, bit) => all | (1n << bit), 0n);

/** 把机器人 `bot`（号）拉进服务器的邀请链接。 */
export function inviteLink(bot) {
  return `https://discord.com/oauth2/authorize?client_id=${encodeURIComponent(bot)}&scope=bot&permissions=${INVITE_PERMISSIONS}`;
}

/** 查的结果一行：`ok` 的打勾，不然画提醒（样子同 Telegram 的，class 通用）。 */
function checkRow(ok, text, detail) {
  const row = element('div', ok ? 'tg-check ok' : 'tg-check warn');
  row.append(icon(ok ? 'i-check' : 'i-eye-off'));
  const words = element('div', 'grow');
  words.append(element('b', null, text));
  if (detail) words.append(element('small', 'faint', detail));
  row.append(words);
  return row;
}

/** 读消息内容没开：为什么、开的三步。 */
export function contentNotice() {
  const notice = element('div', 'plug-notice tg-privacy');
  notice.append(element('p', null, say('dc/content-why')));
  const steps = element('ol');
  for (const key of ['dc/content-step-1', 'dc/content-step-2', 'dc/content-step-3']) steps.append(element('li', null, say(key)));
  notice.append(steps);
  return notice;
}

/** 邀请链接那一块：一个能点开的链接、一个复制按钮。 */
export function inviteBlock(bot) {
  const link = inviteLink(bot);
  const box = element('div', 'dc-invite');
  const open = element('a', 'act-link', say('dc/invite-open'));
  open.href = link;
  open.target = '_blank';
  open.rel = 'noopener noreferrer';
  const copier = element('button', 'btn', say('dialog/copy'));
  copier.type = 'button';
  copier.addEventListener('click', () => copy(link));
  box.append(open, copier);
  return box;
}

/** 新建连接查完以后那一屏的几行：令牌、连得上、读消息内容（没开的带后果和三步）、拉进服务器。 */
export function checkRows(probe) {
  const box = element('div', 'tg-checks');
  box.append(
    checkRow(true, say('tg/token-ok'), say('dc/token-ok-detail', { name: probe.name || probe.username || probe.bot, username: probe.username || probe.bot, bot: probe.bot })),
    checkRow(true, say('dc/reach-ok')),
    probe.content ? checkRow(true, say('dc/content-on')) : checkRow(false, say('dc/content-off')),
  );
  if (!probe.content) box.append(contentNotice());
  const invite = checkRow(true, say('dc/invite'), say('dc/invite-guilds', { guilds: probe.guilds ?? 0 }));
  invite.querySelector('.grow').append(inviteBlock(probe.bot));
  box.append(invite);
  return box;
}

/** 连接设置里读消息内容那一行（开着、没开，能重新检查）和邀请链接那一行：交回几行。 */
export function contentRows(row, status, { request, one }) {
  const state = element('span', 'tg-privacy-state');
  const notice = contentNotice();
  const draw = (on) => {
    state.replaceChildren(element('span', on ? 'dot on' : 'dot warn'), document.createTextNode(` ${say(on ? 'dc/content-on-short' : 'dc/content-off-short')}`));
    notice.hidden = on;
  };
  const again = element('button', 'btn', say('tg/check-again'));
  again.addEventListener('click', async () => {
    again.disabled = true;
    try {
      draw(Boolean((await request('connection.check', one?.bot ? { bot: one.bot } : { index: one?.index })).content));
    } catch {
      // 查不成的照旧。
    }
    again.disabled = false;
  });
  draw(status.content !== false);
  row.append(state, again);
  return [row, notice];
}

/** 邀请链接那一行（认不出机器人号的连接没有）。 */
export function inviteRow(row, one) {
  if (!one?.bot) return [];
  row.append(inviteBlock(one.bot));
  return [row];
}
