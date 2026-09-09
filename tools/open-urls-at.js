/*
 * Click the "Open Multiple URLs" button at an exact clock time.
 * Use it on the page that already holds your URLs:
 * https://www.websiteplanet.com/webtools/multiple-url/
 *
 * 1. Open the page. Put your URLs in the box on the page.
 * 2. Allow pop-ups for the site: lock icon -> Site settings -> Pop-ups -> Allow.
 * 3. Open DevTools (F12) -> Console. Type "allow pasting" once if Chrome asks for it.
 * 4. Edit HOUR / MINUTE below, paste this whole block, press Enter.
 * 5. Paste it again with a different time for a second job. Jobs are independent.
 *
 * This script types nothing. It only presses the button.
 *
 * Useful commands:
 *   __openUrlsJobs                 list scheduled jobs
 *   __openUrlsJobs[0].cancel()     cancel one job
 *   __cancelOpenUrls()             cancel every job
 */
(function () {
  "use strict";

  // ======================= EDIT THESE ==============================
  var HOUR = 17;            // 0..23
  var MINUTE = 0;           // 0..59
  var SECOND = 0;           // 0..59
  var OFFSET_MS = 0;        // Fire this many ms after the time. Use it to correct lag.
  var REPEAT_DAILY = false; // true = arm again for the same time tomorrow.
  // =================================================================

  var TICK_MS = 200;        // Worker check interval.
  var SPIN_MS = 400;        // Precise final wait, so the click lands on the exact second.

  var store = window.__openUrlsJobs || (window.__openUrlsJobs = []);
  var tag = "[open-urls #" + (store.length + 1) + "]";
  function log() { console.log.apply(console, [tag].concat([].slice.call(arguments))); }
  function warn() { console.warn.apply(console, [tag].concat([].slice.call(arguments))); }

  function findButton() {
    var sels = ["#mu-form button.mu-form-button-submit", "#mu-form button[type=submit]",
      "button.mu-form-button-submit", "form button[type=submit]"];
    for (var i = 0; i < sels.length; i++) {
      var b = document.querySelector(sels[i]);
      if (b) { return b; }
    }
    return [].slice.call(document.querySelectorAll("button, input[type=submit], a")).filter(function (el) {
      return /^open\s*(multiple\s*)?(all\s*)?urls?$/i.test((el.textContent || el.value || "").trim());
    })[0] || null;
  }

  var box = document.getElementById("mu-list") || document.querySelector("#mu-form textarea");
  var btn = findButton();
  if (!btn) {
    console.error(tag, "The Open Multiple URLs button is not on this page. Open the tool page first.");
    return;
  }

  var target = new Date();
  target.setHours(HOUR, MINUTE, SECOND, 0);
  target = new Date(target.getTime() + OFFSET_MS);
  if (target.getTime() <= Date.now()) { target.setDate(target.getDate() + 1); }

  var job = { target: target, offsetMs: OFFSET_MS, repeatDaily: REPEAT_DAILY, done: false };

  function stop() {
    if (job.worker) { job.worker.terminate(); job.worker = null; }
    if (job.interval) { clearInterval(job.interval); job.interval = null; }
  }
  job.cancel = function () {
    stop();
    job.done = true;
    store.splice(store.indexOf(job), 1);
    log("Cancelled.");
  };

  function run() {
    var t0 = Date.now();
    btn.click();
    log("Clicked \"" + (btn.textContent || btn.value).trim() + "\" at " + new Date().toLocaleTimeString() +
      (t0 - job.target.getTime() > 0 ? ", " + (t0 - job.target.getTime()) + "ms late." : "."));

    if (REPEAT_DAILY) {
      job.target = new Date(job.target.getTime() + 24 * 3600 * 1000);
      start();
    } else {
      stop();
      job.done = true;
      store.splice(store.indexOf(job), 1);
    }
  }

  function tick() {
    if (job.done) { stop(); return; }
    var ms = job.target.getTime() - Date.now();
    if (ms > 0 && ms <= SPIN_MS) {
      // Short busy wait. It removes the last TICK_MS of jitter.
      while (Date.now() < job.target.getTime()) { /* spin */ }
      ms = 0;
    }
    if (ms <= 0) { run(); return; }
    if (ms % 60000 < TICK_MS) {
      log(Math.floor(ms / 60000) + " min left (target " + job.target.toLocaleTimeString() + ").");
    }
  }

  function start() {
    stop();
    // Chrome slows timers in a background tab. A Worker timer stays accurate.
    try {
      var src = "var t=null;onmessage=function(e){if(t){clearInterval(t);t=null;}" +
        "if(e.data.go){t=setInterval(function(){postMessage(1)},e.data.tick);}};";
      var url = URL.createObjectURL(new Blob([src], { type: "text/javascript" }));
      job.worker = new Worker(url);
      URL.revokeObjectURL(url);
      job.worker.onmessage = tick;
      job.worker.postMessage({ go: true, tick: TICK_MS });
    } catch (err) {
      job.interval = setInterval(tick, TICK_MS);
      warn("No Worker available, using a page timer. Keep this tab in the foreground.");
    }
  }

  store.push(job);
  start();
  window.__cancelOpenUrls = function () {
    store.slice().forEach(function (j) { j.cancel(); });
  };

  if (box && !box.value.trim()) {
    warn("The URL box is empty right now. Fill it before the timer fires.");
  }
  log("Armed for " + job.target.toLocaleString() + " (in " +
    Math.round((job.target.getTime() - Date.now()) / 1000) + "s)." +
    (REPEAT_DAILY ? " Repeats daily." : ""));
})();
