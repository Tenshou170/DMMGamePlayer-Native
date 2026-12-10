<script lang="ts">
  import MissionStepTree from "../../src/lib/components/MissionStepTree.svelte";
  import MissionRelatedApps from "../../src/lib/components/MissionRelatedApps.svelte";
  import { setLocale } from "../../src/lib/i18n.svelte";
  import type { MissionDetail } from "../../src/lib/types.js";

  setLocale("en");

  const activeMission: MissionDetail = {
    id: "active",
    title: "Active mission",
    category: "daily",
    status: "progressing",
    description: null,
    notes: null,
    icon: null,
    link: "https://example.test/mission",
    action: null,
    related_apps: [{
      title: "Related game",
      icon: null,
      link: "https://example.test/related",
      product_id: "related",
    }],
    requested: 2,
    achieved: 1,
    m_medal: 3,
    dmm_point: 0,
    gr_point: 0,
    expire_at: null,
    is_button_visible: true,
    is_locked: false,
    show_reward_bulk_claim_banner: false,
    is_claimable: false,
    reward_type: "mission",
    missions: [
      {
        id: "nested",
        title: "Nested mission",
        category: "daily",
        status: "completed",
        description: null,
        notes: null,
        icon: null,
        link: null,
        action: null,
        related_apps: [],
        requested: 1,
        achieved: 1,
        m_medal: 0,
        dmm_point: 0,
        gr_point: 0,
        expire_at: null,
        is_button_visible: false,
        is_locked: false,
        show_reward_bulk_claim_banner: false,
        is_claimable: false,
        reward_type: "mission",
        missions: [],
      },
    ],
  };
  const lockedMission: MissionDetail = {
    ...activeMission,
    id: "locked",
    title: "Locked mission",
    status: "preparation",
    is_button_visible: false,
    is_locked: true,
    missions: [
      {
        ...activeMission,
        id: "locked-child",
        title: "Locked child mission",
        missions: [],
      },
    ],
  };
  const sequenceLockedMission: MissionDetail = {
    ...activeMission,
    id: "sequence-locked",
    title: "Sequence locked mission",
    missions: [],
  };
  const sequenceFirstMission: MissionDetail = {
    ...activeMission,
    id: "sequence-first",
    title: "Sequence first mission",
    missions: [],
  };
  let openedId = $state("");
  let challengedId = $state("");
  let openedLink = $state("");

  function recordOpened(mission: MissionDetail) {
    openedId = mission.id;
  }

  function recordChallenge(mission: MissionDetail) {
    challengedId = mission.id;
  }

  function recordLink(url: string) {
    openedLink = url;
  }
</script>

<MissionStepTree
  missions={[activeMission, lockedMission]}
  challenging={false}
  claiming={false}
  onOpenDetails={recordOpened}
  onChallenge={recordChallenge}
  onClaim={() => {}}
/>

<MissionStepTree
  missions={[sequenceFirstMission, sequenceLockedMission]}
  lockFollowing
  challenging={false}
  claiming={false}
  onChallenge={recordChallenge}
  onClaim={() => {}}
/>

<MissionRelatedApps apps={activeMission.related_apps} onOpenLink={recordLink} />
<output data-testid="opened-id">{openedId}</output>
<output data-testid="challenged-id">{challengedId}</output>
<output data-testid="opened-link">{openedLink}</output>
