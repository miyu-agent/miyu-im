// 首页连接卡的重画签名：连接表没变时不重建卡片，避免鼠标悬停状态被反复清掉。

/**
 * 连接卡会读到的字段。宿主重复推送同一张表时，签名保持不变，首页可以保留现有 DOM。
 * @param {Array<any>} connections
 * @returns {string}
 */
export function connectionSignature(connections) {
  return JSON.stringify((connections || []).map((one) => [
    one.id, one.platform, one.bot, one.name, one.connected, one.avatar, one.implementation, one.version,
    one.username, one.trouble, one.since, one.listen,
  ]));
}
