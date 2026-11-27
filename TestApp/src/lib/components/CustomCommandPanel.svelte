<script lang="ts">
  import { tick } from 'svelte';
  import { commandConsole } from '../stores/commandConsole';
  import { executeProtocolCommand, startPressureFile } from '../services/commandExecutor';
  import { commandChoices, selectionInput } from '../services/terminalFiles';

  let command = '';
  let terminalEl: HTMLDivElement;
  let fileInput: HTMLInputElement;
  let inputHistory: string[] = [];
  let historyIndex = 0;
  let draft = '';
  let followOutput = true;
  let choiceVerb: 'PORT' | 'USB' | 'SEND' | null = null;
  let choices: string[] = [];
  let query = '';
  let choiceIndex = -1;
  let choiceStatus = '';
  let choiceList: HTMLDivElement;
  let inputEl: HTMLInputElement;

  $: matches = choices.filter((value) => value.toLowerCase().startsWith(query));

  function closeChoices() {
    choiceVerb = null;
    choices = [];
    choiceIndex = -1;
    choiceStatus = '';
  }

  async function updateChoices(value: string) {
    const selection = selectionInput(value);
    if (!selection) {
      closeChoices();
      return;
    }
    query = selection.query;
    choiceIndex = -1;
    if (choiceVerb === selection.verb) return;
    choiceVerb = selection.verb;
    choices = [];
    choiceStatus = 'Loading options…';
    try {
      const available = await commandChoices(selection.verb);
      if (choiceVerb !== selection.verb) return;
      choices = available;
      choiceStatus = available.length ? '' : 'No options found.';
    } catch (error) {
      if (choiceVerb === selection.verb) choiceStatus = String(error);
    }
  }

  function acceptChoice(value: string) {
    command = `${choiceVerb} ${value}`;
    closeChoices();
    inputEl.focus();
  }

  async function handleSubmit() {
    const trimmed = command.trim();

    if (!trimmed) {
      commandConsole.push('[ERROR] Enter a command or type HELP.', 'error');
      return;
    }

    if (inputHistory.at(-1) !== trimmed) inputHistory = [...inputHistory, trimmed].slice(-100);
    historyIndex = inputHistory.length;
    draft = '';
    const showHelp = /^HELP(?:\s|$)/i.test(trimmed);
    followOutput = !showHelp;
    closeChoices();
    command = '';
    if (trimmed.toUpperCase().replace(/\s+/g, ' ') === 'SIM FILE') {
      fileInput.click();
      return;
    }
    await executeProtocolCommand(trimmed);
    if (showHelp) {
      await tick();
      const output = terminalEl.lastElementChild;
      if (output) {
        terminalEl.scrollTop += output.getBoundingClientRect().top - terminalEl.getBoundingClientRect().top;
      }
    }
  }

  function handleKeydown(event: KeyboardEvent) {
    if (choiceVerb) {
      if (event.key === 'Escape') {
        event.preventDefault();
        closeChoices();
        return;
      }
      if (event.key === 'ArrowUp' || event.key === 'ArrowDown') {
        event.preventDefault();
        if (matches.length) {
          const start = choiceIndex < 0 ? (event.key === 'ArrowUp' ? 0 : -1) : choiceIndex;
          choiceIndex = (start + matches.length + (event.key === 'ArrowUp' ? -1 : 1)) % matches.length;
          void tick().then(() => choiceList?.children[choiceIndex]?.scrollIntoView({ block: 'nearest' }));
        }
        return;
      }
      if (choiceIndex >= 0 && (event.key === 'Tab' || event.key === 'Enter')) {
        event.preventDefault();
        acceptChoice(matches[choiceIndex]);
        if (event.key === 'Enter') void handleSubmit();
        return;
      }
    }
    if (event.key === 'Enter') {
      event.preventDefault();
      handleSubmit();
    }
    if (event.key === 'ArrowUp' || event.key === 'ArrowDown') {
      event.preventDefault();
      if (historyIndex === inputHistory.length) draft = command;
      historyIndex = Math.min(inputHistory.length, Math.max(0,
        historyIndex + (event.key === 'ArrowUp' ? -1 : 1)));
      command = inputHistory[historyIndex] ?? draft;
    }
  }

  function trackScroll() {
    followOutput = terminalEl.scrollHeight - terminalEl.scrollTop - terminalEl.clientHeight < 20;
  }

  function handleFile() {
    const file = fileInput.files?.[0];
    if (file) void startPressureFile(file);
    fileInput.value = '';
  }

  $: if ($commandConsole.lines.length > 0 && followOutput) {
    scrollToBottom();
  }

  async function scrollToBottom() {
    await tick();

    if (terminalEl && followOutput) {
      terminalEl.scrollTop = terminalEl.scrollHeight;
    }
  }
</script>

<section class="panel custom-command-panel">
  <div class="panel-title">Command Terminal</div>

  <!-- svelte-ignore a11y_no_noninteractive_tabindex (Keyboard focus enables scrolling through the log.) -->
  <div class="custom-command-terminal" bind:this={terminalEl} on:scroll={trackScroll} role="log" tabindex="0" aria-label="Command output">
    {#each $commandConsole.lines as line}
      <p
        class:success={line.type === 'success'}
        class:error={line.type === 'error'}
      >
        {line.message}
      </p>
    {/each}
  </div>
  <input type="file" accept=".csv,.txt,text/csv,text/plain" bind:this={fileInput} on:change={handleFile} hidden />

  {#if choiceVerb}
    <div class="terminal-choices" bind:this={choiceList} aria-label="Command suggestions">
      {#each matches as value, index}
        <button type="button" class:selected={index === choiceIndex} on:click={() => acceptChoice(value)}>{value}</button>
      {:else}
        <p>{choiceStatus || 'No matching options.'}</p>
      {/each}
    </div>
  {/if}
  <div class="command-form">
    <input
      type="text"
      bind:this={inputEl}
      bind:value={command}
      placeholder="Type HELP"
      aria-label="Command"
      data-selecting={choiceVerb ? 'true' : undefined}
      on:keydown={handleKeydown}
      on:input={(event) => updateChoices(event.currentTarget.value)}
      disabled={$commandConsole.loading}
    />

    <button
      type="button"
      on:click={handleSubmit}
      disabled={$commandConsole.loading}
    >
      {#if $commandConsole.loading}
        Sending...
      {:else}
        Send
      {/if}
    </button>
  </div>
</section>

<style>
  .terminal-choices {
    flex: 0 0 auto;
    max-height: 7rem;
    overflow: auto;
    display: grid;
    gap: 2px;
    margin-bottom: 5px;
    padding: 3px;
    background: white;
    border: var(--border-thin);
    border-radius: 5px;
    font: .77rem var(--font-mono);
  }
  .terminal-choices button {
    padding: 4px 6px;
    border: 0;
    background: #eef3f9;
    color: #142d50;
    cursor: pointer;
    text-align: left;
    font: inherit;
    overflow-wrap: anywhere;
  }
  .terminal-choices .selected, .terminal-choices button:hover {
    background: #142d50;
    color: white;
  }
  .terminal-choices p { padding: 4px 6px; }
</style>
