<script lang="ts">
  import NotificationView from "../../src/lib/components/NotificationView.svelte";
  import { setLocale } from "../../src/lib/i18n.svelte";
  import type { NotificationItem } from "../../src/lib/types.js";

  setLocale("en");
  let items = $state<NotificationItem[]>(
    [101, 202, 303, 404].map((id) => ({
      id,
      title: `Notification ${id}`,
      body: "Test notification",
      link: null,
      image_url: null,
      genre: "release",
      created_at: null,
      is_read: false,
    })),
  );
  let markedIdGroups = $state<number[][]>([]);

  async function markAllAsRead(ids: number[]) {
    markedIdGroups.push(ids);
    await new Promise((resolve) => setTimeout(resolve, 100));
    const markedIds = new Set(ids);
    items = items.map((item) =>
      markedIds.has(item.id) ? { ...item, is_read: true } : item,
    );
  }
</script>

<NotificationView
  embedded
  {items}
  loading={false}
  error={null}
  onReload={() => {}}
  onRead={async () => {}}
  onReadAll={markAllAsRead}
  onOpenLink={() => {}}
/>

<output data-testid="marked-id-groups">{JSON.stringify(markedIdGroups)}</output>
