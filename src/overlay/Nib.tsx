import React, { useEffect, useRef } from "react";

// The pen in the recording capsule. While you talk, your voice draws an ink
// line that ends in the nib. When the words are being written out, the nib runs
// back along the line, takes the ink in, and lets small drops out of itself.
// Everything follows one number (0 talking, 1 writing), so the change has no
// cuts and plays backwards just as well.
const CHANGE_SECONDS = 0.55;

const clamp = (u: number) => Math.max(0, Math.min(1, u));
const ease = (u: number) =>
  u < 0.5 ? 4 * u * u * u : 1 - Math.pow(-2 * u + 2, 3) / 2;
/** `u` from `from` to `to`, eased. */
const phase = (u: number, from: number, to: number) =>
  ease(clamp((u - from) / (to - from)));
const mix = (a: number, b: number, u: number) => a + (b - a) * u;

interface NibProps {
  /** How loud the voice is now, 0 to 1. */
  loudness: number;
  /** The words are being written out. */
  busy?: boolean;
  width: number;
  height: number;
  color: string;
}

export const Nib: React.FC<NibProps> = ({
  loudness,
  busy = false,
  width,
  height,
  color,
}) => {
  const ref = useRef<HTMLCanvasElement>(null);
  const target = useRef({ loudness, busy });
  target.current = { loudness, busy };

  useEffect(() => {
    const canvas = ref.current;
    const context = canvas?.getContext("2d");
    if (!canvas || !context) return;
    const scale = window.devicePixelRatio || 1;
    canvas.width = width * scale;
    canvas.height = height * scale;
    context.scale(scale, scale);

    const still = window.matchMedia("(prefers-reduced-motion: reduce)").matches;
    const centre = width / 2;
    const middle = height / 2;
    const left = width * 0.1;
    const right = width - left;
    // The loudest swing that stays inside the capsule.
    const swing = height * 0.3;
    let voice = 0;
    let progress = target.current.busy ? 1 : 0;
    let turn = 0;
    let previous: number | null = null;
    let frame = 0;

    const nib = (x: number, y: number, radius: number, angle: number) => {
      context.save();
      context.translate(x, y);
      context.rotate(angle);
      context.beginPath();
      context.moveTo(0, -radius);
      context.lineTo(radius, 0);
      context.lineTo(0, radius);
      context.lineTo(-radius, 0);
      context.closePath();
      context.fill();
      context.restore();
    };

    const draw = (now: number) => {
      const step =
        previous === null ? 0 : Math.min(0.05, (now - previous) / 1000);
      previous = now;
      const time = still ? 0 : now / 1000;
      const writing = target.current.busy;
      const want = writing ? 0 : Math.min(1, target.current.loudness * 3);
      voice += (want - voice) * (want > voice ? 0.25 : 0.1);
      progress = still
        ? Number(writing)
        : clamp(progress + ((writing ? 1 : -1) * step) / CHANGE_SECONDS);

      const settle = phase(progress, 0, 0.5);
      const head = mix(right, centre, phase(progress, 0, 0.75));
      const tail = mix(left, centre, phase(progress, 0.08, 0.8));
      const drops = phase(progress, 0.55, 1);
      const amount = (1.1 + voice * swing) * (1 - settle);
      // The line's height at x; it is still at both of its resting ends.
      const at = (x: number) => {
        const u = clamp((x - left) / (right - left));
        const shape = Math.pow(Math.sin(Math.PI * u), 1.4);
        const wave =
          Math.sin(u * 17 - time * 7) * 0.72 +
          Math.sin(u * 29 - time * 10.5) * 0.28;
        return middle + wave * shape * amount;
      };

      context.clearRect(0, 0, width, height);
      context.strokeStyle = color;
      context.fillStyle = color;
      context.lineCap = "round";

      if (head - tail > 0.5) {
        let weight = 0;
        let x = tail;
        let y = at(x);
        for (let i = 1; i <= 220; i++) {
          const nextX = mix(tail, head, i / 220);
          const nextY = at(nextX);
          // A broad nib: thick on down strokes, thin on the way across.
          const slope = Math.atan2(nextY - y, nextX - x);
          const thick = 1.1 + 2.2 * Math.abs(Math.sin(slope + 0.7));
          weight = weight ? weight + (thick - weight) * 0.25 : thick;
          context.lineWidth = weight;
          context.beginPath();
          context.moveTo(x, y);
          context.lineTo(nextX, nextY);
          context.stroke();
          x = nextX;
          y = nextY;
        }
      }

      // The drops come out of the nib and pulse one after the other.
      const beat = (i: number) =>
        still ? 0.5 : 0.5 + 0.5 * Math.sin(time * 5.2 - i * 0.75);
      for (const i of [-2, -1, 1, 2]) {
        if (!drops) break;
        context.globalAlpha = (0.35 + beat(i) * 0.65) * drops;
        nib(centre + i * 26 * drops, middle, (2.2 + beat(i) * 2.4) * drops, 0);
      }
      context.globalAlpha = 1;

      // The nib turns while writing, and comes to rest square again.
      const quarter = Math.PI / 2;
      if (drops) turn += step * 1.6 * drops;
      else turn += (Math.round(turn / quarter) * quarter - turn) * 0.2;
      const radius = mix(4.5, 7 + beat(0) * 2 * drops, settle);
      nib(head, at(head), radius, turn);

      frame = requestAnimationFrame(draw);
    };
    frame = requestAnimationFrame(draw);
    return () => cancelAnimationFrame(frame);
  }, [width, height, color]);

  return <canvas ref={ref} style={{ width, height }} aria-hidden="true" />;
};
