import test from 'node:test';
import assert from 'node:assert/strict';
import { connectionSignature } from '../im/site/pages/home/connection-signature.js';

const connection = () => ({
  id: 'qq:3777256749', platform: 'qq', bot: '3777256749', name: 'Dito', connected: true,
  avatar: 'avatar', implementation: 'SnowLuma', version: '1.14.15-node', username: '',
  trouble: null, since: 1766749600000, listen: 3456,
});

test('相同连接表的重复推送签名相同，首页不重建悬停中的卡片', () => {
  assert.equal(connectionSignature([connection()]), connectionSignature([connection()]));
});

test('连接卡字段变化时签名变化，需要重画', () => {
  const before = connectionSignature([connection()]);
  const after = connection();
  after.connected = false;
  assert.notEqual(before, connectionSignature([after]));
});
