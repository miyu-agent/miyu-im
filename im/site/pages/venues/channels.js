// 服务器卡浮窗的「频道」页（施工 I-308，Discord）：服务器卡管这个服务器所有频道，频道也能另设一张卡、盖过服务器那张。
//
// - 照 Discord 左栏的样子画（tree.js，施工 I-323）：不在分类里的频道在最前面，一个分类一段、点标题收起展开，频道一行是「# 名字」。
// - 已经有自己的卡的写「已另设」，整行能点：关掉这个浮窗、打开那张频道卡的。
// - 没有的一个「另设」：交 cards.add（同新建，带选中的平台和机器人号），加好了关掉这个浮窗、打开新卡的；不成的照新建提示一句。
import { element, say } from '../../shell/i18n.js';
import { sect } from '../../shell/sect.js';
import { toast } from '../../shell/dialog.js';
import { channelLabel, sectionBlock, sections } from './tree.js';

/** 画这一页：`one` 是服务器卡，`context` 要有 request、hasCard(type, id)、openCard(type, id)，`close` 关掉这个浮窗。 */
export function drawChannels(one, context, close) {
  const page = sect(null, say('venue/channels-hint'));
  const list = element('div', 'channel-list');
  // 照 Discord 左栏的样子（施工 I-323）：不在分类里的在最前面，一个分类一段、点标题收起展开。收起着的记在这张卡的浮窗上。
  const closed = (one.closedSections ||= new Set());
  for (const part of sections(one.channels || [])) {
    const rows = part.channels.map((channel) => row(channel, context, close));
    list.append(sectionBlock(part.name, rows, { closed, key: part.name }));
  }
  page.body.append(list);
  return [page.box];
}

/** 一个频道一行。 */
function row(channel, context, close) {
  const own = context.hasCard?.('group', channel.id);
  const line = element('div', own ? 'pick sub' : 'pick sub still');
  line.append(channelLabel(channel.name));
  if (own) {
    line.append(element('span', 'faint', say('venue/channel-own')));
    line.addEventListener('click', () => {
      close();
      context.openCard('group', channel.id);
    });
    return line;
  }
  const add = element('button', 'btn', say('venue/channel-add'));
  add.addEventListener('click', async () => {
    add.disabled = true;
    try {
      const answer = await context.request('cards.add', { value: channel.id });
      if (answer.id) {
        close();
        context.openCard('group', String(answer.id));
        return;
      }
      toast(answer.message || say('failed/save'));
    } catch {
      toast(say('failed/save'));
    }
    add.disabled = false;
  });
  line.append(add);
  return line;
}
