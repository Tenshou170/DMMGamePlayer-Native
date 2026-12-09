const notificationGenreLabelKeys: Record<string, string> = {
  release: "notification_genre_release",
  news: "notification_genre_news",
  reservedgame: "notification_genre_reservedgame",
  monthlypayment: "notification_genre_monthlypayment",
  preopen: "notification_genre_preopen",
  history: "notification_genre_history",
};

export function notificationConfigLabel(
  genre: string,
  apiLabel: string,
  translate: (key: string) => string,
): string {
  const key = notificationGenreLabelKeys[genre];
  return key ? translate(key) : apiLabel || genre;
}
