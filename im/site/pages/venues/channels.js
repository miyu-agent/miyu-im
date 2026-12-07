// 服务器卡浮窗的「频道」页（施工 I-308，Discord）：服务器卡管这个服务器所有频道，频道也能另设一张卡、盖过服务器那张。
//
// - 一行一个 AI 在的频道，照卡片里 channels 的先后（model.js，宿主照 Discord 里的先后交），分类的名字写在它那几个频道上面。
// - 已经有自己的卡的写「已另设」，整行能点：关掉这个浮窗、打开那张频道卡的。
// - 没有的一个「另设」：交 cards.add（同新建，带选中的平台和机器人号），加好了关掉这个浮窗、打开新卡的；不成的照新建提示一句。
import { element, say } from '../../shell/i18n.js';
import { sect } from '../../shell/sect.js';
import { toast } from '../../shell/dialog.js';
import { channelName } from './names.js';

/** 画这一页：`one` 是服务器卡，`context` 要有 request、hasCard(type, id)、openCard(type, id)，`close` 关掉这个浮窗。 */
export function drawChannels(one, context, close) {
  const page = sect(null, say('venue/channels-hint'));
  const list = element('div', 'channel-list');
  // 照 Discord 里的样子（施工 I-321）：先是不在分类里的，再一个分类一段，分类的名字写在这一段上面。
  let section = null;
  for (const channel of one.channels || []) {
    if (channel.section && channel.section !== section) list.append(element('div', 'pick-section', channel.section));
    section = channel.section;
    list.append(row(channel, context, close));
  }
  page.body.append(list);
  return [page.box];
}

/** 一个频道一行。 */
function row(channel, context, close) {
  const own = context.hasCard?.('group', channel.id);
  const line = element('div', own ? 'pick' : 'pick still');
  line.append(element('div', 'grow', channelName(channel.name)));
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
