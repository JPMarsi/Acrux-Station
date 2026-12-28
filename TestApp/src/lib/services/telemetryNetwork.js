// One redraw per chart per browser frame, including after a network backlog.
const jobs = new Map();
let scheduled = 0;
export const metrics = { chart: 0, gap: 0, late: 0, pending: 0 };

/** @param {() => void} draw */
export function scheduleChart(draw) {
  jobs.set(draw, draw);
  if (!scheduled) scheduled = requestAnimationFrame(() => {
    scheduled = 0;
    const start = performance.now();
    const batch = [...jobs.values()];
    jobs.clear();
    for (const job of batch) job();
    metrics.chart = Math.max(metrics.chart, Math.round(performance.now() - start));
  });
}

/** @param {() => void} draw */
export function cancelChart(draw) { jobs.delete(draw); }

/**
 * Rust owns transport and reconnects. Presentation uses the host's monotonic
 * clock relative to the fastest observed delivery, never the two PCs' UTC.
 * @param {Record<string, (payload: any) => void>} handlers
 * @param {() => void} reset
 * @param {(value:boolean) => void} offline
 */
export function presentation(handlers, reset, offline) {
  let session = '', cursor = 0, baseline = Infinity, delay = 0, epoch = -1;
  let timer = 0;
  /** @type {{time:number,name:string,payload:any}[]} */
  const queue = [];

  function flush() {
    window.clearTimeout(timer);
    const now = performance.now();
    while (queue.length) {
      const remaining = delay ? queue[0].time + baseline + delay - now : 0;
      if (remaining > 0) {
        timer = window.setTimeout(flush, Math.ceil(remaining));
        break;
      }
      const event = queue.shift();
      if (event) handlers[event.name](event.payload);
    }
    metrics.pending = queue.length;
  }

  /** @param {any} frame */
  function receive(frame) {
    if (!Array.isArray(frame?.events) || !Number.isSafeInteger(frame.first)) return;
    const now = performance.now();
    const sent = Number.isFinite(frame.sent) ? frame.sent : now;
    if (session !== frame.session || frame.first > cursor) {
      queue.length = 0;
      baseline = Infinity;
      session = frame.session;
      cursor = frame.first;
      reset();
    }
    if (epoch !== frame.reset) {
      epoch = frame.reset;
      metrics.chart = metrics.gap = metrics.late = 0;
    }
    delay = Math.min(1000, Math.max(0, Number(frame.buffer) || 0));
    baseline = Math.min(baseline, now - sent);
    for (const [name, payload, stamp] of frame.events.slice(cursor - frame.first)) {
      cursor++;
      if (!Object.hasOwn(handlers, name)) continue;
      if (name === 'telemetry-session-reset') {
        queue.length = 0;
        handlers[name](payload);
        continue;
      }
      const time = Number.isFinite(stamp) ? stamp : sent;
      if (delay && now > time + baseline + delay) metrics.late++;
      queue.push({ time, name, payload });
    }
    flush();
    handlers['link-status-update'](frame.link ?? { espnow_connected: false });
    handlers['csv-recording-update'](frame.csv ?? { active: false });
    offline(false);
  }

  function disconnect() {
    delay = 0;
    flush();
    baseline = Infinity;
    offline(true);
  }
  return { receive, disconnect, destroy: () => window.clearTimeout(timer) };
}
