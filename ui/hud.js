const $ = (s) => document.querySelector(s),
  { listen, emitTo } = window.__TAURI__.event,
  { invoke } = window.__TAURI__.core,
  bar = $("#bar");
let demoTimer,
  timer,
  sample = false,
  token = 0,
  waves = [],
  since = 0,
  waiting = 0;
function action(kind) {
  clearTimeout(demoTimer);
  clearInterval(timer);
  if (sample) {
    invoke("hide_hud");
    sample = false;
    return;
  }
  emitTo("main", "hud-action", [kind, token]);
}
$("#cancel").innerHTML = icons.x;
$("#cancel").onclick = () => action("cancel");
function button(label, kind, icon) {
  let b = document.createElement("button");
  b.innerHTML = icons[icon];
  b.append(label);
  b.onclick = () => action(kind);
  $("#actions").append(b);
}
const reduce = matchMedia("(prefers-reduced-motion: reduce)");
let motion,
  leaving = false,
  lastOpen = -500;
listen("depart", () => {
  clearTimeout(demoTimer);
  clearInterval(timer);
  leaving = true;
  bar.style.pointerEvents = "none";
  if (motion) motion.cancel();
  if (reduce.matches) {
    bar.hidden = true;
    return;
  }
  motion = svaraSpring(bar, "out");
  motion.onfinish = () => {
    if (leaving) {
      bar.hidden = true;
      motion.cancel();
    }
  };
});
function render(o) {
  const fresh = bar.hidden || leaving;
  leaving = false;
  bar.style.pointerEvents = "auto";
  const oldHeight = bar.offsetHeight;
  if (fresh) {
    lastOpen = performance.now();
    if (motion) motion.cancel();
    motion = svaraSpring(bar, "in");
  } else if (!reduce.matches && performance.now() - lastOpen > 490) {
    requestAnimationFrame(() => {
      if (!leaving && oldHeight !== bar.offsetHeight)
        svaraSpring(bar, "resize");
    });
  }
  clearTimeout(demoTimer);
  clearInterval(timer);
  sample = !!o.demo;
  token = o.id;
  bar.hidden = false;
  bar.dataset.mode = o.mode;
  $("#title").textContent = o.title;
  $("#badge").textContent = o.badge || "";
  $("#actions").replaceChildren();
  $("#body").textContent = o.text || "";
  $("#line").style.width = "0";
  if (o.mode === "listen") {
    since = Date.now();
    waiting = 0;
    $("#body").innerHTML = '<div id="waves">' + "<b></b>".repeat(37) + "</div>";
    waves = [...document.querySelectorAll("b")];
    waves.forEach((b) => (b.style.height = "3px"));
    button("Stop", "stop", "square");
    timer = setInterval(() => {
      const n = Math.floor((Date.now() - since) / 1000);
      $("#badge").textContent = waiting
        ? "Pause · " + (waiting / 1000).toFixed(1) + "s"
        : String(Math.floor(n / 60)).padStart(2, 0) +
          ":" +
          String(n % 60).padStart(2, 0);
    }, 120);
  } else if (o.mode === "review") {
    button("Review", "review", "pencil-line");
    if (o.auto) {
      button("Pause", "hold", "pause");
    }
    if (o.target)
      button(
        o.auto ? "Send" : "Insert",
        o.auto ? "send" : "insert",
        "corner-down-left",
      );
    if (o.auto) {
      const end = performance.now() + o.ms;
      timer = setInterval(() => {
        let rem = Math.max(0, end - performance.now());
        $("#badge").textContent = "Enter in " + (rem / 1000).toFixed(1) + "s";
        $("#line").style.width = (rem / o.ms) * 100 + "%";
        if (rem <= 0) action("send");
      }, 50);
    }
  } else if (o.mode === "message") {
    button("Open Svara", "review", "arrow-up-right");
  } else if (o.mode === "ok")
    timer = setTimeout(() => {
      if (bar.dataset.mode === "ok") action("cancel");
    }, 1600);
}
listen("view", (e) => render(e.payload));
listen("level", (e) => {
  if (bar.dataset.mode === "listen") {
    waves.forEach(
      (b, i) =>
        (b.style.height =
          3 +
          Math.min(1, e.payload * 8) *
            (0.35 + 0.65 * Math.abs(Math.cos(i * 0.47 + Date.now() / 148))) *
            28 *
            Math.sin((i / 37) * Math.PI) +
          "px"),
    );
  }
});
listen("rest", (e) => {
  waiting = e.payload;
  $("#title").textContent = waiting ? "Still listening…" : "Listening";
});
listen("demo", () => {
  render({ mode: "listen", demo: true, title: "Listening · Demo" });
  clearInterval(timer);
  let t = 0;
  timer = setInterval(() => {
    t += 0.35;
    waves.forEach(
      (b, i) =>
        (b.style.height =
          3 +
          Math.abs(Math.cos(i * 0.4 + t)) * 25 * Math.sin((i / 37) * Math.PI) +
          "px"),
    );
  }, 48);
  demoTimer = setTimeout(() => {
    render({ mode: "busy", demo: true, title: "Transcribing…", badge: "Demo" });
    demoTimer = setTimeout(() => {
      render({
        mode: "review",
        demo: true,
        target: true,
        title: "Preview · Demo",
        badge: "No text will be sent",
        text: "Kal ki meeting shaam 5 baje rakh lete hain.",
      });
      demoTimer = setTimeout(() => action("cancel"), 4000);
    }, 780);
  }, 1900);
});
