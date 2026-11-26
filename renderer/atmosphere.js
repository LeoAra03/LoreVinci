const PRESETS = {
  calma: { particles: 24, speed: 0.14, blur: 18, opacity: 0.28 },
  tensa: { particles: 38, speed: 0.3, blur: 12, opacity: 0.4 },
  violenta: { particles: 54, speed: 0.55, blur: 8, opacity: 0.5 },
  misterio: { particles: 30, speed: 0.18, blur: 26, opacity: 0.34 },
  duelo: { particles: 16, speed: 0.1, blur: 30, opacity: 0.26 },
};

export class Atmosphere {
  constructor(canvas) {
    this.canvas = canvas;
    this.ctx = canvas.getContext('2d', { alpha: true });
    this.palette = ['#0b0d10', '#1c232c', '#3f6d8c'];
    this.preset = PRESETS.calma;
    this.dots = [];
    this.paused = false;
    this.last = 0;
    this.raf = null;

    this.resize();
    addEventListener('resize', () => this.resize());
    document.addEventListener('visibilitychange', () => (document.hidden ? this.stop() : this.start()));
    this.start();
  }

  set(palette, mood) {
    if (palette?.length) this.palette = palette;
    this.preset = PRESETS[mood] || PRESETS.calma;
    this.seed();
  }

  resize() {
    const dpr = Math.min(devicePixelRatio || 1, 2);
    this.canvas.width = innerWidth * dpr;
    this.canvas.height = innerHeight * dpr;
    this.ctx.setTransform(dpr, 0, 0, dpr, 0, 0);
    this.seed();
  }

  seed() {
    const { particles } = this.preset;
    this.dots = Array.from({ length: particles }, () => ({
      x: Math.random() * innerWidth,
      y: Math.random() * innerHeight,
      r: 0.6 + Math.random() * 2.2,
      v: 0.2 + Math.random() * 0.9,
      a: 0.15 + Math.random() * 0.5,
      c: this.palette[1 + Math.floor(Math.random() * (this.palette.length - 1))],
    }));
  }

  pause(v) { this.paused = v; }

  start() {
    if (this.raf) return;
    const loop = (t) => {
      this.raf = requestAnimationFrame(loop);
      if (this.paused || t - this.last < 16.6) return;
      this.last = t;
      this.draw();
    };
    this.raf = requestAnimationFrame(loop);
  }

  stop() {
    cancelAnimationFrame(this.raf);
    this.raf = null;
  }

  draw() {
    const { width, height } = this.canvas;
    this.ctx.clearRect(0, 0, width, height);
    this.ctx.globalAlpha = this.preset.opacity;
    this.ctx.filter = `blur(${this.preset.blur}px)`;

    for (const d of this.dots) {
      d.y -= d.v * this.preset.speed * 4;
      if (d.y < -10) {
        d.y = height + 10;
        d.x = Math.random() * width;
      }
      this.ctx.globalAlpha = d.a * this.preset.opacity;
      this.ctx.fillStyle = d.c;
      this.ctx.beginPath();
      this.ctx.arc(d.x, d.y, d.r, 0, Math.PI * 2);
      this.ctx.fill();
    }
    this.ctx.filter = 'none';
  }
}

export function applyPalette(palette) {
  const root = document.documentElement;
  const [bg, line, accent, accent2, ink] = palette;
  root.style.setProperty('--bg-0', bg);
  root.style.setProperty('--line', line);
  root.style.setProperty('--accent', accent);
  root.style.setProperty('--accent-2', accent2);
  root.style.setProperty('--ink', ink);
}
