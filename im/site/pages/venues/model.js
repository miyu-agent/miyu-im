// 会话页的数据（施工 I-7 上）：宿主的 cards.get 交来卡片、每一格的默认值、私聊白名单、AI 在的群和好友（带问到它的机器人）、人格，
// 这里拼成墙上一张一张的卡。
//
// - 先「会话默认值」（`cards.json` 的 `defaults`，2026-10-20 从设置页挪过来，kind 是 defaults、照群卡的格画），再「陌生群」「陌生私聊」
//   两张兜底卡，再群聊名单（卡片里的群），再私聊白名单（白名单里的人，加上有卡的；卡是存第一格时才建的）。
// - 是否回复（on）：卡上写了的照它；没写的群卡回复，「陌生群」「陌生私聊」不回复（这一格卡片一定写进规则，不看下面几层）。私聊白名单
//   里的人没有这一格（在名单里就是要回）。
// - 名字照 AI 在的群、好友的表，表里没有的写号。

/** 一张卡：kind（defaults、other_groups、other_privates、group、private）、type（group、private：筛选用）、id（号，兜底卡没有）、
 *  name、members、bot（问到它的机器人的号）、scopeBot（卡管的号：只管一个号的卡是那个号，整个平台的是 null；施工 I-81 中）、
 *  set（卡上写了的格）、defaults（每一格的 {value, from}）、on（是否回复，没有这一格的是 null）。
 *  群卡还有（施工 I-308，Discord 的号可以是服务器的、也可以是频道的）：within（频道所在服务器的号，不是频道、不认得的是 null）、
 *  known（号在 AI 所在的群里，认得）、channels（这张卡是服务器时，AI 在它底下的频道 [{id, name}]，不是的是空的）。 */
export function entries(answer) {
  const cards = answer.cards || {};
  const defaults = answer.defaults || {};
  const groups = new Map((answer.groups || []).map((one) => [String(one.id), one]));
  const friends = new Map((answer.friends || []).map((one) => [String(one.id), one]));
  const all = [
    entry('defaults', 'group', null, cards.defaults, defaults.defaults),
    // 私聊默认值（施工 I-112）：宿主交的是写过的，没写过的照群聊默认值里私聊卡也有的格。
    entry('private_defaults', 'private', null, cards.private_defaults, defaults.private_defaults),
    entry('other_groups', 'group', null, cards.other_groups, defaults.other_groups),
    entry('other_privates', 'private', null, cards.other_privates, defaults.other_privates),
  ];
  const listed = [];
  for (const card of cards.groups || []) {
    const id = String(card.id);
    const known = groups.get(id);
    listed.push({
      ...entry('group', 'group', id, card.set, defaults.groups?.[id]),
      name: known?.name || id,
      members: known?.members ?? null,
      bot: known?.bot ?? null,
      scopeBot: card.bot ?? null,
      within: known?.within != null ? String(known.within) : null,
      known: Boolean(known),
      channels: channelsOf(id, answer.groups || []),
    });
  }
  all.push(...nested(listed));
  const sets = new Map((cards.privates || []).map((card) => [String(card.id), card.set]));
  const scopes = new Map((cards.privates || []).map((card) => [String(card.id), card.bot ?? null]));
  const people = [...new Set([...(answer.whitelist || []).map(String), ...sets.keys()])];
  for (const id of people) {
    const known = friends.get(id);
    all.push({
      ...entry('private', 'private', id, sets.get(id), defaults.privates?.[id]),
      name: known?.name || id,
      bot: known?.bot ?? null,
      scopeBot: scopes.get(id) ?? null,
    });
  }
  return all;
}

/** 服务器 `id` 底下 AI 在的频道（Discord：`answer.groups` 里 within 是它的那几项），[{id, name}]；不是服务器的是空的。 */
function channelsOf(id, known) {
  return known
    .filter((one) => one.within != null && String(one.within) === id)
    .map((one) => ({ id: String(one.id), name: one.name || String(one.id), section: one.section || null }));
}

/** 群卡的先后：服务器也有卡的频道卡挪到那张服务器卡后面紧跟着（同一服务器的几张照原来的先后），别的不动。 */
function nested(cards) {
  const servers = new Set(cards.filter((one) => !one.within).map((one) => one.id));
  const under = (one) => one.within !== null && servers.has(one.within);
  const ordered = [];
  const placed = new Set();
  for (const one of cards) {
    if (under(one)) continue;
    const kids = cards.filter((each) => under(each) && each.within === one.id && !placed.has(each));
    for (const each of kids) placed.add(each);
    ordered.push(one, ...kids);
  }
  return ordered;
}

function entry(kind, type, id, set, defaults) {
  const card = set || {};
  const shown = defaults || {};
  const on = kind === 'private' || isDefaults({ kind }) ? null : card.on ?? kind === 'group';
  return { kind, type, id, name: '', members: null, bot: null, scopeBot: null, set: card, defaults: shown, on };
}

/** 是不是群聊、私聊默认值那两张（施工 I-112：原来只有一张「会话默认值」）。 */
export function isDefaults(one) {
  return one.kind === 'defaults' || one.kind === 'private_defaults';
}

/** 页面交给 cards.save_one 的那张卡。 */
export function cardOf(one) {
  // 号照原样交（施工 I-85 中：别的平台的号是字、负数；宿主数、字都认）。
  return one.id ? { kind: one.kind, id: one.id } : { kind: one.kind };
}

/** 移出 `one` 时交的那张卡：照卡自己管的号（整个平台的写 null），不补选中的号（施工 I-81 中）。 */
export function ownCardOf(one) {
  return { ...cardOf(one), bot: one.scopeBot ?? null };
}

/** 把 `one` 的 `key` 那一格改成 `value`：和默认一样的交 null（恢复默认，卡上只写和默认不一样的）。是否回复的默认见上；别的照卡
 *  下面几层。 */
export function valueFor(one, key, value) {
  const fallback = key === 'on' ? one.kind === 'group' : one.defaults[key]?.value;
  return fallback !== undefined && JSON.stringify(fallback) === JSON.stringify(value) ? null : value;
}
