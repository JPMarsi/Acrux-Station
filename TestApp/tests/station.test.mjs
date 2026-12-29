import test from 'node:test';
import assert from 'node:assert/strict';
import { readPressureSamples, playPressure } from '../src/lib/services/pressurePlayback.js';
import { presentation, scheduleChart } from '../src/lib/services/telemetryNetwork.js';

test('pressure file, sequence and 1 Hz playback without hardware', async () => {
  const samples = readPressureSamples('# profile\nPRESSURE_PA\n101325\nCMD,TEAM_ID,SIMP,99000\n98000');
  assert.throws(() => readPressureSamples('101325\ninvalid'), /Line 2/);
  assert.throws(() => readPressureSamples('9999'));
  const commands = [], times = [];
  await playPressure(samples, async command => {
    commands.push(command);
    if (command.includes('SIMP')) times.push(performance.now());
  }, new AbortController().signal);
  assert.deepEqual(commands, ['SIM,ENABLE','SIM,ACTIVATE','SIMP,101325','SIMP,99000','SIMP,98000'].map(c => 'CMD,4039,' + c));
  const intervals = times.slice(1).map((t,i) => Math.round(t-times[i]));
  console.log('SIMP intervals (ms)', intervals);
  assert.ok(intervals.every(dt => dt >= 950 && dt < 1250));
});

test('cancelling playback prevents later samples', async () => {
  const abort = new AbortController();
  let count = 0;
  await playPressure([101325,99000], async command => {
    if (command.includes('SIMP')) { count++; abort.abort(); }
  }, abort.signal);
  assert.equal(count,1);
});

test('LAN reconnect, deduplication and host restart', () => {
  const received = [];
  let offline;
  globalThis.window = {clearTimeout(){}};
  try {
    const client = presentation({
      'container-telemetry-update': p => received.push(p),
      'link-status-update'(){}, 'csv-recording-update'(){}
    }, () => received.length = 0, state => offline = state);
    const send = (session, ...samples) => client.receive({
      session, first:0, events:samples.map(p => ['container-telemetry-update', p])
    });
    send('A',1,2);
    client.disconnect();
    assert.equal(offline,true);
    send('A',1,2,3);
    assert.equal(offline,false);
    assert.deepEqual(received,[1,2,3]);
    send('B',1);
    assert.deepEqual(received,[1]);
    client.destroy();
  } finally {delete globalThis.window;}
});

test('buffer absorbs a late frame, disabling flushes and charts draw once', () => {
  const original = globalThis.performance;
  let now=0, tick, next, draws=0;
  globalThis.performance={now:()=>now};
  globalThis.window={setTimeout:fn=>{tick=fn;return 1},clearTimeout(){}};
  globalThis.requestAnimationFrame=fn=>{next=fn;return 1};
  try {
    const seen=[];
    const draw=()=>draws++;
    const client=presentation({
      sample:p=>{seen.push(p);scheduleChart(draw)},
      'link-status-update'(){},'csv-recording-update'(){}
    },()=>{},()=>{});
    const send=(first,sent,buffer)=>client.receive({session:'A',first,sent,buffer,events:[['sample',first,sent]]});
    send(0,0,250);
    assert.deepEqual(seen,[]);
    now=250;tick();
    now=400;send(1,250,250);
    assert.deepEqual(seen,[0]);
    now=500;tick();
    assert.deepEqual(seen,[0,1]);
    now=505;send(2,500,250);
    now=750;send(3,750,0);
    assert.deepEqual(seen,[0,1,2,3]);
    next();
    assert.equal(draws,1);
  } finally {
    globalThis.performance=original;
    delete globalThis.window;
    delete globalThis.requestAnimationFrame;
  }
});

test('demo terminal commands stay local and separate from SIM', async () => {
  const { wireCommand, commandHelp } = await import('../src/lib/services/commandCatalog.js');
  for (const action of ['start','status','stop']) {
    assert.equal(wireCommand('demo  ' + action), 'DEMO ' + action.toUpperCase());
  }
  assert.match(commandHelp('DEMO'), /DEMO START/);
  assert.equal(wireCommand('SIM ENABLE'), 'CMD,4039,SIM,ENABLE');
  assert.equal(wireCommand('SIM ACTIVATE'), 'CMD,4039,SIM,ACTIVATE');
  assert.equal(wireCommand('SIMP 101325'), 'CMD,4039,SIMP,101325');
  assert.equal(wireCommand('SIM DISABLE'), 'CMD,4039,SIM,DISABLE');
});

test('NET commands remain local and limit the delay to one second', async () => {
  const { wireCommand } = await import('../src/lib/services/commandCatalog.js');
  for (const cmd of ['NET STATUS','NET STATS','NET RESET','NET BUFFER 0','NET BUFFER 250','NET BUFFER 1000']) {
    assert.equal(wireCommand(cmd.toLowerCase()),cmd);
  }
  for (const arg of ['-1', '1001', '250.5', 'NaN']) assert.throws(()=>wireCommand('NET BUFFER '+arg));
});

test('4039 flight commands and pressure profiles cannot drift to a different team', async () => {
  const { wireCommand } = await import('../src/lib/services/commandCatalog.js');
  assert.equal(wireCommand('CX ON'), 'CMD,4039,CX,ON');
  assert.equal(wireCommand('CAL POCKET'), 'CMD,4039P,CAL,BARO');
  assert.equal(wireCommand('CAL GYRO'), 'CMD,4039P,CAL,GYRO');
  assert.equal(wireCommand('MEC YAW 1500'), 'CMD,4039P,MEC,YAW,1500');
  assert.deepEqual(readPressureSamples('CMD,4039,SIMP,98765'), [98765]);
  assert.throws(() => readPressureSamples('CMD,9999,SIMP,98765'), /team 4039/);
});
