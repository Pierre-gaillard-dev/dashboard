import { describe, expect, it } from 'vitest';
import { nextStatusDates } from '../src/features/tickets/status-dates.ts';
import { slugify } from '../src/lib/slug.ts';

describe('slugify', () => {
  it('normalise accents, casse et ponctuation', () => {
    expect(slugify('Mon Projet Été !')).toBe('mon-projet-ete');
    expect(slugify('  Dashboard -- Overkill  ')).toBe('dashboard-overkill');
  });

  it('renvoie une valeur par défaut si rien ne reste', () => {
    expect(slugify('!!!')).toBe('sans-titre');
  });
});

describe('nextStatusDates', () => {
  const now = new Date('2026-12-15T10:00:00Z');
  const before = new Date('2026-12-01T10:00:00Z');
  const empty = { startDate: null, endDate: null };

  it('remplit startDate au premier passage en in_progress', () => {
    expect(nextStatusDates('todo', 'in_progress', empty, now)).toEqual({ startDate: now, endDate: null });
  });

  it('ne remplace pas une startDate existante', () => {
    expect(nextStatusDates('todo', 'in_progress', { startDate: before, endDate: null }, now).startDate).toBe(
      before,
    );
  });

  it('remplit endDate au passage en done', () => {
    expect(nextStatusDates('in_progress', 'done', { startDate: before, endDate: null }, now)).toEqual({
      startDate: before,
      endDate: now,
    });
  });

  it('garde endDate entre deux statuts done', () => {
    expect(nextStatusDates('done', 'done', { startDate: null, endDate: before }, now).endDate).toBe(before);
  });

  it('efface endDate quand le ticket revient en arrière', () => {
    expect(nextStatusDates('done', 'todo', { startDate: before, endDate: before }, now)).toEqual({
      startDate: before,
      endDate: null,
    });
  });

  it('applique les règles à la création (from = null)', () => {
    expect(nextStatusDates(null, 'done', empty, now)).toEqual({ startDate: null, endDate: now });
  });
});
