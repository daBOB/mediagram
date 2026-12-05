const KEEP = 200;

/** Phone-to-TV delay over the last samples, in ms. */
export class DelayStats {
  private samples: number[] = [];

  add(ms: number) {
    this.samples.push(ms);
    if (this.samples.length > KEEP) this.samples.shift();
  }

  summary(): { n: number; median: number; p95: number } {
    const n = this.samples.length;
    if (n === 0) return { n, median: 0, p95: 0 };
    const s = [...this.samples].sort((a, b) => a - b);
    const median = n % 2 ? s[(n - 1) / 2] : (s[n / 2 - 1] + s[n / 2]) / 2;
    return { n, median, p95: s[Math.ceil(0.95 * n) - 1] };
  }
}
