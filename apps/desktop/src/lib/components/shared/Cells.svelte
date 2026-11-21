<script lang="ts">
  interface Props {
    done: number;
    total: number;
    /** A colour token name: cyan, pink, violet… */
    color?: string;
  }
  let { done, total, color = "cyan" }: Props = $props();
</script>

<span class="cells" style="--c:var(--{color})" aria-hidden="true">
  {#each Array(Math.max(total, 0)) as _, i (i)}<i class:on={i < done}></i>{/each}
</span>
