<script lang="ts">
  interface Props {
    chosen: boolean;
  }
  let { chosen }: Props = $props();
</script>

<!-- Shown in place of × while a section chooses rows; the whole row is the click target. -->
<span class="mark" class:chosen aria-hidden="true">{chosen ? "✓" : ""}</span>

<style>
  .mark {
    position: absolute;
    inset-block-start: 50%;
    inset-inline-end: 8px;
    translate: 0 -50%;
    display: grid;
    place-items: center;
    inline-size: 18px;
    block-size: 18px;
    border-radius: 5px;
    box-shadow: inset 0 0 0 1.5px var(--line2);
    font-size: 12px;
    font-weight: 700;
    pointer-events: none;
  }
  .chosen {
    background: var(--pink);
    color: var(--on-accent);
    box-shadow: none;
  }
</style>
