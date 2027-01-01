const assert = require('node:assert/strict');
const fs = require('node:fs');
const vm = require('node:vm');

const ops = [];
const ctx = vm.createContext({
  window: {}, pgRegister() {}, pgListen() {},
  pgConfirm(title, message, action, confirm) { confirm(); },
  send: op => ops.push(op),
  FormData: class { constructor(form) { return Object.entries(form.fields); } }
});
const js = name => fs.readFileSync('app/ui/js/' + name + '.js', 'utf8');
const ipc = js('ipc');
vm.runInContext(ipc.slice(ipc.indexOf('const HTML_ESCAPES'), ipc.indexOf('const AGENT_EVENT_HANDLERS')), ctx);
for (const name of ['hermes_views', 'pages_hermes_hub']) vm.runInContext(js(name), ctx);
const state = vm.runInContext('hhState', ctx);
const rt = {
  id: 'r1', name: 'Report <1>', enabled: true, cronExpr: 'daily:07:30',
  targetChannel: 'office', nextRunAt: 1800000000, prompt: 'Report'
};
const bot = { id: 'bot', botMode247: true, routines: [rt] };
const payload = {
  bots: { profiles: [bot] },
  gateway: { channels: [{ id: 'office', enabled: true }, { id: 'hidden', enabled: false }] }
};
ctx.window.hermesHubRender(payload);
const html = () => ctx.hhRoutines(bot, state);
assert.ok(html().includes(new Date(rt.nextRunAt * 1000).toLocaleString()));
assert.match(html(), /Report &lt;1&gt;/);
assert.doesNotMatch(html(), /hidden|undefined/);
ctx.window.hermesHubRender({ ...payload, stopped: true });
assert.match(html(), /data-rt-action="run" disabled/);
ctx.window.hermesHubRender(payload);
rt.enabled = false;
assert.match(html(), /Next Paused/);
rt.enabled = true;

const handlers = {};
const form = {
  fields: { name: 'A', cronExpr: 'every:5m', targetChannel: 'office', prompt: 'Summary' },
  addEventListener(type, fun) { handlers[type] = fun; },
  querySelector() { return null; }
};
const section = {
  dataset: { rtBot: bot.id },
  querySelector: key => key === 'form' ? form : { focus() {} },
  querySelectorAll: () => ['edit', 'toggle', 'run', 'delete'].map(action => ({
    dataset: { rtAction: action },
    closest: () => ({ dataset: { rtId: rt.id } }),
    addEventListener(type, fun) { handlers[action] = fun; }
  }))
};
ctx.hhWireRoutines({ querySelectorAll: () => [section] });
const submit = () => handlers.submit({ preventDefault() {} });
handlers.input();
submit();
assert.deepEqual({ ...ops.pop() }, { op: 'hermesRoutineAdd', routineId: '', botId: bot.id, ...form.fields });
ctx.window.hermesRoutineSaved({ botId: bot.id, routineId: '' });
assert.equal(state.routineDrafts.size, 0);
handlers.edit();
assert.match(html(), /value="office" selected/);
state.gateway.channels[0].enabled = false;
assert.match(html(), /Unavailable/);
state.gateway.channels[0].enabled = true;
handlers.input();
submit();
assert.equal(ops.pop().routineId, rt.id);
for (const [action, op] of [['toggle', 'Toggle'], ['run', 'RunNow'], ['delete', 'Delete']]) {
  handlers[action]();
  assert.deepEqual({ ...ops.pop() }, { op: 'hermesRoutine' + op, routineId: rt.id, botId: bot.id });
}
bot.routines = [];
ctx.window.hermesHubRender(payload);
assert.equal(state.routineDrafts.size, 0);
console.log('Routine UI tests passed');
