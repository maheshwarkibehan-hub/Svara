const $ = (s) => document.querySelector(s),
  all = (s) => document.querySelectorAll(s),
  { invoke } = window.__TAURI__.core,
  { listen } = window.__TAURI__.event;
all("[data-i]").forEach((n) => (n.outerHTML = icons[n.dataset.i]));
const keys = ["Ctrl", "Alt", "Space"]
    .map((s) => "<kbd>" + s + "</kbd>")
    .join(" "),
  box = $("textarea"),
  canvas = $("canvas"),
  ctx = canvas.getContext("2d");
let prefs = {
  lang: "hi",
  remote: false,
  smart: false,
  output: "roman",

  wait: "3200",
  delay: "4000",
  send: "yes",
  format: true,
  replace: true,
  remember: false,
  device: "",
  pairs: [],
  history: [],
  ...JSON.parse(localStorage.getItem("prefs") || "{}"),
};
let installed = false;
function useApex() {
  return (
    installed &&
    prefs.speech !== "lite" &&
    prefs.lang === "hi" &&
    prefs.output !== "native"
  );
}
function showEngine() {
  $("#speech").value = installed && prefs.speech !== "lite" ? "auto" : "lite";
  $("#speech").options[0].disabled = !installed;
  $("#engineHint").textContent = installed
    ? "English-only and As spoken use Akshar."
    : "Add SvaraSpeech next to the app for Apex.";
}
invoke("apex_ready").then((ok) => {
  installed = ok;
  showEngine();
});
$("#speech").onchange = (e) => {
  prefs.speech = e.target.value;
  save();
  showEngine();
};
let state = "idle",
  start = 0,
  elapsed = 0,
  volume = 0,
  timer,
  frame,
  target = false,
  hot = true,
  mode = "clean",
  raw = "",
  edited = null,
  toastTimer,
  old = null;
const save = () => localStorage.setItem("prefs", JSON.stringify(prefs));
function toast(s) {
  clearTimeout(toastTimer);
  $("#toast").textContent = s;
  $("#toast").hidden = false;
  toastTimer = setTimeout(() => ($("#toast").hidden = true), 3600);
}
function draw(t = 0) {
  const w = canvas.clientWidth,
    h = canvas.clientHeight,
    r = Math.min(2, devicePixelRatio);
  if (
    canvas.width !== Math.round(w * r) ||
    canvas.height !== Math.round(h * r)
  ) {
    canvas.width = Math.round(w * r);
    canvas.height = Math.round(h * r);
  }
  ctx.setTransform(r, 0, 0, r, 0, 0);
  ctx.clearRect(0, 0, w, h);
  const live = state === "live",
    amp = live ? 0.83 + volume * 0.7 : 1;
  const gradient = ctx.createLinearGradient(0, 0, w, 0);
  for (const [x, c] of [
    [0, "#ffac74"],
    [0.19, "#ff581d"],
    [0.39, "#ff8852"],
    [0.53, "#ffb888"],
    [0.69, "#ff6638"],
    [0.84, "#ff4c22"],
    [1, "#ff995a"],
  ])
    gradient.addColorStop(x, c);
  ctx.strokeStyle = gradient;
  ctx.lineWidth = 0.95;
  for (let k = 0; k < 64; k++) {
    let q = k / 63;
    ctx.beginPath();
    ctx.globalAlpha = 0.23 + 0.47 * Math.pow(Math.sin(q * Math.PI), 2);
    for (let x = 0; x <= w + 3; x += 3) {
      const f = x / w,
        side = f < 0.5 ? 1 : -1,
        d = Math.abs(f - 0.5) * 2;
      const a = d * 0.96 + 0.03,
        phase = side > 0 ? 0 : 0.7;
      const wave =
        Math.sin(a * 9.1 + q * 2.5 - 1.4 + phase + t) * 0.132 +
        Math.sin(a * 15.6 - q * 1.4 + 1.13 + phase + t) * 0.052 +
        Math.sin(a * 12 + 1.8 + phase - t) * 0.145 * (q - 0.45);
      const envelope = Math.pow(Math.sin(d * 2.53), 1.3);
      const y =
        h * (0.501 + side * wave * amp * envelope + (q - 0.5) * 0.118 * d);
      if (x === 0) ctx.moveTo(x, y);
      else ctx.lineTo(x, y);
    }
    ctx.stroke();
  }
  ctx.globalAlpha = 1;
}
new ResizeObserver(() => draw()).observe(canvas);
function animate(now) {
  if (state !== "live") return;
  if (!frame || now - frame > 44) {
    draw(now * 0.002);
    volume *= 0.89;
    frame = now;
  }
  if (
    !document.hidden &&
    !matchMedia("(prefers-reduced-motion: reduce)").matches
  )
    requestAnimationFrame(animate);
}
document.addEventListener("visibilitychange", () => {
  if (
    !document.hidden &&
    state === "live" &&
    !matchMedia("(prefers-reduced-motion: reduce)").matches
  )
    requestAnimationFrame(animate);
});
function clean(s) {
  let text = s
    .trim()
    .replace(/[ \t]+/g, " ")
    .replace(/ +([,;?!।])/gu, "$1");
  if (prefs.replace && prefs.pairs.length) {
    let map = new Map(prefs.pairs.map(([a, b]) => [a.toLowerCase(), b]));
    let choices = [...map.keys()]
      .sort((a, b) => b.length - a.length)
      .map((k) => k.replace(/[.*+?^$()|[\]\\{}]/g, "\\$&"));
    const boundary = "[\\p{L}\\p{N}\\p{M}_]";
    text = text.replace(
      new RegExp(
        "(?<!" + boundary + ")(" + choices.join("|") + ")(?!" + boundary + ")",
        "giu",
      ),
      (m) => map.get(m.toLowerCase()) ?? m,
    );
  }
  if (!prefs.format) return prefs.output === "native" ? text : roman(text);
  return compose(disfluencies(text), prefs.output !== "native");
}
let ticket = 0,
  writing = false;
function draftBusy(active) {
  writing = active;
  $("#refine").disabled = active;
  $("#refine").lastChild.textContent = active ? "Writing…" : "AI Rewrite";
  $("#output").disabled = active || state !== "idle";
  $("#copy").disabled = active || !box.value.trim();
}
async function rewriteNow(inHud = false) {
  if (!raw.trim() || writing || state !== "idle") return;
  const id = ++ticket,
    src = raw,
    session = sequence;
  const text = disfluencies(src.replace(/[ \t]+/g, " "));
  draftBusy(true);
  if (inHud) view("busy", "Writing locally…", { badge: "AI" });
  try {
    let result = await invoke("rewrite", { text, output: prefs.output });
    if (id !== ticket || src !== raw) return;
    if (prefs.output === "en" && /[\u0900-\u097f]/.test(result))
      throw Error("English translation incomplete. Review the transcript.");
    if (prefs.output === "roman") result = roman(result);
    edited = result.trim();
    setMode("clean");
    toast("AI draft · Check names, numbers and meaning");
    if (inHud && session === sequence && floating) {
      readyText = edited.replace(/\s*\n+\s*/g, " ");
      review(false);
    }
  } catch (e) {
    if (id !== ticket) return;
    toast(String(e));
    if (inHud && session === sequence && floating)
      view("message", "Draft unavailable", { text: String(e) });
  } finally {
    if (id === ticket) {
      draftBusy(false);
      update();
    }
  }
}
function invalidate() {
  ticket++;
  draftBusy(false);
}
$("#output").value = prefs.output;
$("#output").onchange = (e) => {
  if (floating) closePreview();
  prefs.output = e.target.value;
  save();
  edited = null;
  setMode("clean");
  if (raw && (prefs.output === "en" || prefs.smart)) rewriteNow();
};
$("#refine").onclick = () => {
  if (floating) closePreview();
  if (!raw && box.value.trim()) {
    raw = box.value;
    edited = null;
  }
  rewriteNow();
};
function update() {
  let n = box.value.trim() ? box.value.trim().split(/\s+/).length : 0;
  $("#count").textContent = n + " word" + (n === 1 ? "" : "s");
  $("#clear").disabled = !box.value && !raw && !old;
  $("#clear").title =
    old && !box.value ? "Restore previous text" : "Clear transcript";
  $("#clear").innerHTML = icons[old && !box.value ? "rotate-ccw" : "trash-2"];
  $("#reset").hidden = edited === null || mode !== "clean";
  $("#copy").disabled = !n || writing;
  $("#refine").disabled = writing || !n || state !== "idle";
  $("#insert").hidden = !target || !n || state !== "idle";
}
function display() {
  $("#original").classList.toggle("selected", mode === "original");
  $("#clean").classList.toggle("selected", mode === "clean");
  const before = box.value;
  box.value = mode === "original" ? raw : (edited ?? clean(raw));
  if (
    box.value !== before &&
    !matchMedia("(prefers-reduced-motion: reduce)").matches
  )
    svaraSpring(box, "text");
  update();
}
function setMode(m) {
  mode = m;
  display();
}
$("#original").onclick = () => setMode("original");
$("#clean").onclick = () => setMode("clean");
box.oninput = () => {
  if (floating) closePreview();
  invalidate();
  if (mode === "original") {
    raw = box.value;
    edited = null;
  } else {
    edited = box.value;
  }
  update();
};
$("#reset").onclick = () => {
  edited = null;
  display();
};
$("#clear").onclick = () => {
  if (floating) closePreview();
  invalidate();
  if (old && !box.value) {
    [raw, edited, mode] = old;
    old = null;
  } else {
    old = [raw, edited, mode];
    raw = "";
    edited = null;
    target = false;
    toast("Cleared. Click the restore arrow to undo.");
  }
  display();
};
$("#copy").onclick = async () => {
  try {
    await navigator.clipboard.writeText(box.value);
    toast("Copied to clipboard");
  } catch {
    box.select();
    toast("Press Ctrl + C to copy");
  }
};
$("#insert").onclick = async () => {
  try {
    await invoke("insert", { text: box.value, send: false });
    target = false;
    update();
  } catch (e) {
    toast(e);
  }
};
function hint() {
  $("#hint").innerHTML =
    state === "idle"
      ? hot
        ? "Click the mic or press " + keys
        : "Click the mic to start"
      : state === "live"
        ? 'Listening · Click to stop <button id="cancel">Cancel</button>'
        : state === "opening"
          ? "Starting microphone…"
          : "Transcribing on this device…";
  if ($("#cancel"))
    $("#cancel").onclick = () => invoke("stop", { cancel: true });
}
function status(s) {
  state = s;
  if (s !== "idle") invalidate();
  $("#output").disabled = s !== "idle" || writing;
  clearInterval(timer);
  $(".hero").classList.toggle("live", s === "live");
  $("#mic").innerHTML = icons[s === "live" ? "square" : "mic"];
  $("#mic").disabled = !["idle", "live"].includes(s);
  $("#mic").title = s === "live" ? "Stop recording" : "Start dictation";
  $("#mic").setAttribute("aria-label", $("#mic").title);
  $("#lang").disabled = $("#import").disabled = box.readOnly = s !== "idle";
  if (s === "live") {
    start = Date.now();
    volume = 0;
    timer = setInterval(() => clock((Date.now() - start) / 1000), 150);
    if (
      !document.hidden &&
      !matchMedia("(prefers-reduced-motion: reduce)").matches
    )
      requestAnimationFrame(animate);
  } else draw();
  if (s === "idle") clock(elapsed);
  hint();
  update();
}
function clock(s) {
  $("#time").textContent =
    String(Math.floor(s / 60)).padStart(2, "0") +
    ":" +
    String(Math.floor(s % 60)).padStart(2, "0");
}
function receive(text, seconds) {
  if (!text) {
    target = false;
    status("idle");
    return;
  }
  elapsed = seconds;
  raw = text;
  mode = "clean";
  edited = null;
  old = null;
  display();
  status("idle");
  if (!floating && (prefs.smart || prefs.output === "en")) rewriteNow();
  if (prefs.remember) {
    prefs.history.unshift({ text, at: Date.now() });
    prefs.history = prefs.history.slice(0, 50);
    save();
  }
}
function error(e) {
  if (floating) view("message", "Recording stopped", { text: String(e) });
  target = false;
  status("idle");
  toast(String(e));
}
async function toggle(hasTarget = false, remote = false) {
  if (state === "live") {
    status("busy");
    await invoke("stop", { cancel: false });
    return;
  }
  if (state !== "idle") return;
  $("dialog").close();
  go("studio");
  target = hasTarget;
  status("opening");
  clock(0);
  try {
    await invoke("record", {
      apex: useApex(),
      english: prefs.lang === "en",
      device: prefs.device,
      pause: remote ? Number(prefs.wait) : 0,
    });
  } catch (e) {
    error(e);
  }
}
$("#mic").onclick = () => {
  if (floating && state === "idle") closePreview();
  toggle();
};
document.onkeydown = (e) => {
  if (e.key === "Escape" && ["opening", "live"].includes(state))
    invoke("stop", { cancel: true });
};
$("#import").onclick = () => $("#file").click();
$("#file").onchange = async (e) => {
  if (floating) closePreview();
  const file = e.target.files[0];
  e.target.value = "";
  if (!file || state !== "idle") return;
  if (file.size > 12 * 1024 * 1024)
    return toast("Choose an audio file under 12 MB.");
  target = false;
  status("busy");
  try {
    const c = new OfflineAudioContext(1, 1, 16000),
      b = await c.decodeAudioData(await file.arrayBuffer());
    if (b.duration > 30) throw Error("Choose an audio clip up to 30 seconds.");
    const pcm = new Float32Array(b.length);
    for (let j = 0; j < b.numberOfChannels; j++) {
      const ch = b.getChannelData(j);
      for (let i = 0; i < pcm.length; i++) pcm[i] += ch[i] / b.numberOfChannels;
    }
    const s = await invoke("decode", pcm.buffer, {
      headers: { language: useApex() ? "apex" : prefs.lang },
    });
    receive(s, b.duration);
  } catch (e) {
    error(e);
  }
};
function go(id) {
  if (floating && state === "idle" && id !== "studio") closePreview();
  if (state !== "idle") return;
  const next = document.getElementById(id),
    changed = next.hidden;
  all("section").forEach((n) => (n.hidden = n.id !== id));
  if (changed) svaraSpring(next, "page");
  all("[data-go]").forEach((n) =>
    n.classList.toggle("active", n.dataset.go === id),
  );
  if (id === "history") recent();
  if (id === "dictionary") dictionary();
  if (id === "settings") devices();
  if (id === "studio") display();
  window.scrollTo(0, 0);
}
all("[data-go]").forEach((b) => (b.onclick = () => go(b.dataset.go)));
function row(root, title, note, remove, open) {
  const r = document.createElement("div");
  r.className = "row";
  const t = document.createElement("div");
  t.textContent = title;
  t.style.flex = "1";
  const small = document.createElement("small");
  small.textContent = note;
  t.append(small);
  r.append(t);
  if (open) {
    const b = document.createElement("button");
    b.className = "outline";
    b.textContent = "Open";
    b.onclick = open;
    r.append(b);
  }
  const del = document.createElement("button");
  del.className = "icon";
  del.title = "Remove";
  del.innerHTML = icons["trash-2"];
  del.onclick = remove;
  r.append(del);
  $(root).append(r);
}
function dictionary() {
  $("#words").replaceChildren();
  if (!prefs.pairs.length)
    $("#words").innerHTML =
      '<div class="empty">' +
      icons["book-open"] +
      "Add your first phrase above.</div>";
  prefs.pairs.forEach(([a, b], i) =>
    row("#words", b, "Spoken as “" + a + "”", () => {
      prefs.pairs.splice(i, 1);
      save();
      dictionary();
    }),
  );
}
$("#pair").onsubmit = (e) => {
  e.preventDefault();
  const a = $("#from").value.trim().replace(/\s+/g, " "),
    b = $("#to").value.trim();
  if (!a || !b) return toast("Enter both phrases.");
  prefs.pairs = prefs.pairs.filter(
    ([k]) => k.toLowerCase() !== a.toLowerCase(),
  );
  prefs.pairs.unshift([a, b]);
  save();
  e.target.reset();
  dictionary();
};
function recent() {
  $("#recent").replaceChildren();
  $("#wipe").hidden = !prefs.history.length;
  if (!prefs.history.length)
    $("#recent").innerHTML =
      '<div class="empty">' + icons.history + "No saved transcripts</div>";
  prefs.history.forEach(({ text, at }, i) =>
    row(
      "#recent",
      text,
      new Date(at).toLocaleString(),
      () => {
        prefs.history.splice(i, 1);
        save();
        recent();
      },
      () => {
        invalidate();
        mode = "clean";
        raw = text;
        edited = null;
        target = false;
        elapsed = 0;
        clock(0);
        old = null;
        go("studio");
        if (prefs.smart || prefs.output === "en") rewriteNow();
      },
    ),
  );
}
$("#wipe").onclick = () => {
  if (confirm("Delete every saved transcript from this device?")) {
    prefs.history = [];
    save();
    recent();
  }
};
for (let k of ["remember", "format", "replace", "smart"]) {
  let el = $("#" + k);
  el.checked = prefs[k];
  el.onchange = () => {
    prefs[k] = el.checked;
    save();
    if (k === "remember" && !prefs[k])
      toast("History paused. Clear existing entries separately.");
  };
}
function language() {
  $("#lang").value = prefs.lang;
  $("#langtext").textContent = $("#lang").selectedOptions[0].text;
}
$("#lang").onchange = (e) => {
  prefs.lang = e.target.value;
  save();
  language();
};
async function devices() {
  const d = $("#device"),
    items = await invoke("devices");
  d.replaceChildren(new Option("System default", ""));
  for (let [id, name] of items) d.add(new Option(name, id));
  if (prefs.device && !items.some(([id]) => id === prefs.device))
    d.add(new Option("Unavailable · choose another", prefs.device));
  d.value = prefs.device;
}
$("#device").onchange = (e) => {
  prefs.device = e.target.value;
  save();
};
$("#license").onclick = async () => {
  $("pre").textContent = await invoke("credits");
  $("dialog").showModal();
};
$("#close").onclick = () => $("dialog").close();
language();
display();
status("idle");

let floating = false,
  headset = false,
  sequence = 0,
  submitting = false,
  readyText = "",
  cancelled = false;
const emitHud = (topic, payload) =>
  window.__TAURI__.event.emitTo("hud", topic, payload);
function view(mode, title, extra = {}) {
  if (floating) emitHud("view", { mode, title, id: sequence, ...extra });
}
function closePreview() {
  invalidate();
  sequence++;
  floating = false;
  submitting = false;
  headset = false;
  target = false;
  readyText = "";
  update();
  invoke("hide_hud");
}
function abort() {
  if (submitting) return;
  if (state !== "idle") {
    cancelled = true;
    invoke("stop", { cancel: true });
  }
  closePreview();
}
function review(auto) {
  view(
    "review",
    auto
      ? "Check before sending"
      : target
        ? "Ready to insert"
        : "Transcript ready",
    {
      target,
      auto,
      text: readyText,
      badge: target ? "" : "No verified field",
      ms:
        Number(prefs.delay) +
        Math.min(8000, Math.max(0, readyText.length - 70) * 40),
    },
  );
}
listen("shortcut", (e) => {
  if (state !== "idle" || submitting) {
    invoke("hide_hud");
    return;
  }
  sequence++;
  [target, headset] = e.payload;
  floating = true;
  cancelled = false;
  readyText = "";
  view("busy", "Starting microphone…");
  toggle(target, headset);
});
listen("abort", abort);
listen("end", () => {
  if (state === "live") toggle();
});
listen("listening", () => {
  status("live");
  view("listen", "Listening");
});
listen("meter", (e) => {
  volume = Math.min(1, e.payload * 6);
  if (floating) emitHud("level", e.payload);
});
listen("pause", (e) => {
  if (floating) emitHud("rest", e.payload);
});
listen("thinking", () => {
  status("busy");
  view("busy", "Transcribing…", { badge: "On device" });
});
listen("finished", ({ payload: p }) => {
  if (cancelled) {
    cancelled = false;
    status("idle");
    return;
  }
  if (p.Err) {
    error(p.Err);
    return;
  }
  receive(...p.Ok);
  if (!floating) return;
  if (!p.Ok[0]) {
    closePreview();
    return;
  }
  if (prefs.smart || prefs.output === "en") {
    rewriteNow(true);
    return;
  }
  readyText = clean(p.Ok[0]);
  review(target && headset && prefs.send === "yes" && p.Ok[1] < 179);
});
listen("hud-action", async ({ payload: [action, id] }) => {
  if (!floating || sequence !== id || submitting) return;
  if (action === "cancel") return abort();
  if (action === "stop" && state === "live") return toggle();
  if (action === "review") {
    if (readyText) setMode("clean");
    closePreview();
    return invoke("review");
  }
  if (action === "hold") {
    sequence++;
    return review(false);
  }
  if (
    !target ||
    !readyText ||
    state !== "idle" ||
    !["send", "insert"].includes(action)
  )
    return;
  submitting = true;
  view("busy", "Checking field…");
  try {
    await invoke("insert", {
      text: readyText,
      send: action === "send" && headset && prefs.send === "yes",
    });
  } catch (err) {
    submitting = false;
    view("message", "Check the destination", { text: String(err) });
  }
});
listen("inserted", ({ payload: [ok, sent] }) => {
  submitting = false;
  target = false;
  update();
  const label = ok
    ? sent
      ? "Text inserted · Enter pressed"
      : "Text inserted"
    : "Check the destination";
  if (floating)
    view(ok ? "ok" : "message", label, {
      text: ok
        ? ""
        : "Could not verify insertion. Check the original field before retrying.",
    });
  else toast(label);
});
function armed(on) {
  prefs.remote = on;
  $("#remote").checked = on;
  $("#hands").classList.toggle("on", on);
  $("#hands").setAttribute("aria-pressed", String(on));
  save();
}
listen("armed", ({ payload: on }) => {
  if (!on && $("#remote").checked)
    toast("Media key unavailable. Close other media apps and retry.");
  armed(on);
});
$("#hands").onclick = () => go("settings");
$("#remote").onchange = async (e) => {
  if (!(await invoke("media", { enabled: e.target.checked }))) {
    armed(false);
    toast("Media controls unavailable. Try again.");
  }
};
for (let k of ["wait", "delay", "send"]) {
  let el = $("#" + k);
  el.value = prefs[k];
  el.onchange = () => {
    prefs[k] = el.value;
    save();
  };
}
$("#demo").onclick = () => invoke("demo");
if (prefs.remote) setTimeout(() => invoke("media", { enabled: true }), 600);

setTimeout(async () => {
  hot = await invoke("shortcut_ready");
  $("#key").innerHTML = hot ? keys : "Unavailable";
  if (!hot)
    $("#keyinfo").textContent =
      "Ctrl + Alt + Space is unavailable. Click the mic instead.";
  hint();
}, 800);
