// Bundle with esbuild motion-source.js --bundle --minify --outfile=ui/motion.js (motion 15.0.3)
import { spring } from "motion";
const reduced = matchMedia("(prefers-reduced-motion: reduce)");
// Sample the spring and its derivative once. The WebView compositor plays the resulting keyframes.
function sample(kind) {
  const leave = kind === "out",
    hud = kind === "in" || leave,
    size = kind === "resize",
    panel = kind === "page";
  const duration = leave ? 240 : hud ? 540 : 390;
  const g = spring({
    keyframes: [0, 1],
    stiffness: hud ? 376 : 620,
    damping: hud ? 27 : 37,
    mass: 0.84,
  });
  const count = Math.ceil(duration / 12);
  const positions = Array.from(
    { length: count + 1 },
    (_, i) => g.next((i / count) * (leave ? 300 : duration)).value,
  );
  if (leave) positions.reverse();
  return {
    duration,
    frames: positions.map((p, i) => {
      const speed = Math.abs(
        ((positions[Math.min(count, i + 1)] - positions[Math.max(0, i - 1)]) *
          count) /
          2,
      );
      const dist = i === count ? (leave ? 1 : 0) : 1 - p;
      const blur =
        i === count ? 0 : Math.min(hud ? 12 : 4.2, speed * (hud ? 2.02 : 0.91));
      const transform = hud
        ? "translate3d(-50%," +
          dist * 48 +
          "px,0) scale(" +
          (1 - dist * 0.13) +
          ")"
        : size
          ? "translateX(-50%) scaleY(" + (1 - dist * 0.19) + ")"
          : "translate3d(" +
            (panel ? dist * 15 : 0) +
            "px," +
            dist * 9 +
            "px,0) scale(" +
            (1 - dist * 0.015) +
            ")";
      return {
        transform,
        opacity: size ? 1 : Math.min(1, Math.max(0, (1 - dist) * 1.32)),
        filter: "blur(" + blur.toFixed(2) + "px)",
      };
    }),
  };
}
const cache = new Map();
window.svaraSpring = (node, kind) => {
  if (reduced.matches) return null;
  if (!cache.has(kind)) cache.set(kind, sample(kind));
  const { duration, frames } = cache.get(kind);
  return node.animate(frames, {
    duration,
    easing: "linear",
    fill: kind === "out" ? "forwards" : "none",
  });
};
