<script lang="ts">
  let { text, class: className = "" }: { text: string; class?: string } = $props();

  const paragraphs = $derived(
    text
      .replace(/\r\n/g, "\n")
      .split(/\n{2,}/)
      .map((part) => part.replace(/^\n+|\n+$/g, ""))
      .filter((part) => part.trim().length > 0),
  );
</script>

<div class="text-render {className}">
  {#each paragraphs as paragraph, index (index)}
    <p>{paragraph}</p>
  {/each}
</div>
