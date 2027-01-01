const HISTORY_SECONDS_PER_DAY = 86400;
const HISTORY_RECENT_DAYS = 7;
const HISTORY_GROUPS = [
  { label: 'Today', maxDaysAgo: 0 },
  { label: 'Yesterday', maxDaysAgo: 1 },
  { label: 'Last 7 days', maxDaysAgo: HISTORY_RECENT_DAYS },
  { label: 'Older', maxDaysAgo: Infinity }
];

function startOfDaySeconds(date) {
  return new Date(date.getFullYear(), date.getMonth(), date.getDate()).getTime() / 1000;
}

function daysAgoFor(updatedAt, todayStart) {
  const seconds = Number(updatedAt);
  if (!Number.isFinite(seconds) || seconds <= 0) return Infinity;
  return Math.max(0, Math.ceil((todayStart - seconds) / HISTORY_SECONDS_PER_DAY));
}

function groupThreadsByDate(threads, now) {
  const todayStart = startOfDaySeconds(now || new Date());
  if (threads.every(thread => daysAgoFor(thread.updatedAt, todayStart) === Infinity)) {
    return [{ label: '', items: threads }];
  }
  const buckets = HISTORY_GROUPS.map(group => ({ label: group.label, items: [] }));
  threads.forEach(thread => {
    const daysAgo = daysAgoFor(thread.updatedAt, todayStart);
    const index = HISTORY_GROUPS.findIndex(group => daysAgo <= group.maxDaysAgo);
    buckets[index].items.push(thread);
  });
  return buckets.filter(bucket => bucket.items.length);
}
