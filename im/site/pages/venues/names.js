// 会话卡、浮窗上的名字和号那一行（施工 I-7 上）。号的叫法由平台给（设计 01 第八节第 7 条：界面上不写死「QQ 号」「群号」，平台没给的
// 写「群 ID」「用户 ID」）；同一个平台连着不止一个机器人时，后面写是哪个机器人。
import { say } from '../../shell/i18n.js';
import { venueKinds } from '../home/platforms.js';

/** 卡的名字：兜底卡是「陌生群」「陌生私聊」，会话默认值那张是「会话默认值」。 */
export function titleOf(one) {
  if (one.kind === 'defaults') return say('venues/defaults');
  if (one.kind === 'private_defaults') return say('venues/private-defaults');
  if (one.kind === 'other_groups') return say('venues/other-groups');
  if (one.kind === 'other_privates') return say('venues/other-privates');
  return one.name;
}

/** 名字下面那一行：`context` 是 { platform, bots }。 */
export function idLine(one, context) {
  if (one.kind === 'defaults') return say('venues/defaults-hint');
  if (one.kind === 'private_defaults') return say('venues/private-defaults-hint');
  if (one.kind === 'other_groups') return say('venues/other-groups-hint');
  if (one.kind === 'other_privates') return say('venues/other-privates-hint');
  const parts = [`${idWord(one.type, context.platform, one)} ${one.id}`];
  if (one.members) parts.push(say('venues/members', { count: one.members }));
  if (context.bots.size > 1 && one.bot) parts.push(context.bots.get(String(one.bot)) || String(one.bot));
  return parts.join(' · ');
}

/** 频道的名字只写「#频道名」：宿主交的是「服务器名 #频道名」，取不到的照整段（施工 I-308、I-321）。 */
export function channelName(name) {
  const at = name.lastIndexOf(' #');
  return at >= 0 ? `#${name.slice(at + 2)}` : name;
}

/** 平台 `id` 上群号、用户号的叫法；`one` 是那一张卡（Discord 照它分服务器、频道），没给的写通用的叫法。 */
export function idWord(type, id, one) {
  const kind = venueKinds(id)[type];
  return kind ? kind.id(one) : say(type === 'group' ? 'venues/group-id' : 'venues/user-id');
}
