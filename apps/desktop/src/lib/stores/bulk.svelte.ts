/**
 * Choosing several rail rows to delete together. One rail section at a time is in this mode,
 * so the rows and the section's header share it here.
 */
class BulkStore {
  /** The section choosing rows, or `null` when none is. */
  group = $state<string | null>(null);
  chosen = $state<string[]>([]);

  start(group: string): void {
    this.group = group;
    this.chosen = [];
  }

  stop(): void {
    this.group = null;
    this.chosen = [];
  }

  choosing(group: string): boolean {
    return this.group === group;
  }

  has(key: string): boolean {
    return this.chosen.includes(key);
  }

  toggle(key: string): void {
    this.chosen = this.has(key) ? this.chosen.filter((k) => k !== key) : [...this.chosen, key];
  }

  /** Chooses every key given, or none when they already are all chosen. */
  toggleAll(keys: string[]): void {
    this.chosen = keys.every((k) => this.has(k)) ? [] : [...keys];
  }
}

export const bulk = new BulkStore();
