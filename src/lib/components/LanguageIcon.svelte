<script lang="ts">
  import { normalizeCodeLanguage } from "$lib/codeHighlight";

  interface Props {
    lang: string | undefined;
    size?: number;
  }

  let { lang, size = 14 }: Props = $props();
  let id = $derived(normalizeCodeLanguage(lang));
</script>

<svg
  width={size}
  height={size}
  viewBox="0 0 24 24"
  fill="none"
  aria-hidden="true"
  class="lang-icon"
  style="flex-shrink: 0; display: block;"
>
  {#if id === "typescript"}
    <rect x="1.5" y="1.5" width="21" height="21" rx="4" fill="#3178C6" />
    <text
      x="19.6"
      y="18.6"
      text-anchor="end"
      fill="#FFFFFF"
      font-family="Inter, Segoe UI, system-ui, sans-serif"
      font-size="11.2"
      font-weight="800"
      letter-spacing="-0.6"
    >TS</text>
  {:else if id === "javascript"}
    <rect x="1.5" y="1.5" width="21" height="21" rx="4" fill="#F7DF1E" />
    <text
      x="19.8"
      y="18.8"
      text-anchor="end"
      fill="#18181B"
      font-family="Inter, Segoe UI, system-ui, sans-serif"
      font-size="11.4"
      font-weight="800"
      letter-spacing="-0.5"
    >JS</text>
  {:else if id === "rust"}
    <circle cx="12" cy="12" r="8.2" stroke="#F74C00" stroke-width="2.1" />
    <path
      d="M12 1.6v2.8M12 19.6v2.8M1.6 12h2.8M19.6 12h2.8M4.6 4.6l2 2M17.4 17.4l2 2M19.4 4.6l-2 2M6.6 17.4l-2 2"
      stroke="#F74C00"
      stroke-width="2.2"
      stroke-linecap="round"
    />
    <text
      x="12"
      y="15.8"
      text-anchor="middle"
      fill="#FDBA74"
      font-family="Georgia, Times New Roman, serif"
      font-size="11.5"
      font-weight="700"
    >R</text>
  {:else if id === "python"}
    <path
      d="M11.9 2.2c-3.9 0-3.7 1.7-3.7 1.7v2.4h3.9v.9H6.2S3.4 6.9 3.4 11s2.4 4 2.4 4h1.5v-1.9s-.1-2.5 2.4-2.5h4s2.2 0 2.2-2.2V4.5s.3-2.3-4-2.3Z"
      fill="#3776AB"
    />
    <circle cx="9.8" cy="4.9" r="0.95" fill="#FFFFFF" />
    <path
      d="M12.1 21.8c3.9 0 3.7-1.7 3.7-1.7v-2.4h-3.9v-.9h5.9s2.8.3 2.8-3.8-2.4-4-2.4-4h-1.5v1.9s.1 2.5-2.4 2.5h-4s-2.2 0-2.2 2.2v3.9s-.3 2.3 4 2.3Z"
      fill="#FFD43B"
    />
    <circle cx="14.2" cy="19.1" r="0.95" fill="#18181B" />
  {:else if id === "sql"}
    <ellipse cx="12" cy="5.8" rx="7.5" ry="3" fill="#10B981" fill-opacity="0.22" stroke="#34D399" stroke-width="1.8" />
    <path
      d="M4.5 5.8v6.2c0 1.66 3.36 3 7.5 3s7.5-1.34 7.5-3V5.8"
      stroke="#34D399"
      stroke-width="1.8"
    />
    <path
      d="M4.5 12v6.2c0 1.66 3.36 3 7.5 3s7.5-1.34 7.5-3V12"
      stroke="#34D399"
      stroke-width="1.8"
    />
  {:else if id === "json"}
    <path
      d="M9.2 4.5C7 4.5 6.4 5.6 6.4 7.2v2.4c0 1.2-.8 2.4-2.2 2.4 1.4 0 2.2 1.2 2.2 2.4v2.4c0 1.6.6 2.7 2.8 2.7"
      stroke="#A78BFA"
      stroke-width="2"
      stroke-linecap="round"
      stroke-linejoin="round"
    />
    <path
      d="M14.8 4.5c2.2 0 2.8 1.1 2.8 2.7v2.4c0 1.2.8 2.4 2.2 2.4-1.4 0-2.2 1.2-2.2 2.4v2.4c0 1.6-.6 2.7-2.8 2.7"
      stroke="#A78BFA"
      stroke-width="2"
      stroke-linecap="round"
      stroke-linejoin="round"
    />
    <circle cx="10.4" cy="12" r="1.2" fill="#C4B5FD" />
    <circle cx="13.6" cy="12" r="1.2" fill="#C4B5FD" />
  {:else if id === "bash"}
    <rect x="2" y="3.5" width="20" height="17" rx="3.2" fill="#18221D" stroke="#4ADE80" stroke-width="1.7" />
    <polyline
      points="6.6 9 10.2 12 6.6 15"
      stroke="#4ADE80"
      stroke-width="2"
      stroke-linecap="round"
      stroke-linejoin="round"
    />
    <line x1="12.2" y1="15.2" x2="17" y2="15.2" stroke="#86EFAC" stroke-width="2" stroke-linecap="round" />
  {:else if id === "powershell"}
    <path
      d="M5.4 4.2h15.2c.9 0 1.5.8 1.3 1.7l-2.6 12.2c-.2.9-.9 1.6-1.8 1.6H2.4c-.9 0-1.5-.8-1.3-1.7L3.7 5.8c.2-.9.9-1.6 1.7-1.6Z"
      fill="#3B82F6"
    />
    <polyline
      points="7.2 8.8 11.4 12 6.2 15.2"
      stroke="#FFFFFF"
      stroke-width="2.1"
      stroke-linecap="round"
      stroke-linejoin="round"
    />
    <line x1="11.8" y1="15.4" x2="16.2" y2="15.4" stroke="#FFFFFF" stroke-width="2" stroke-linecap="round" />
  {:else if id === "html"}
    <path d="M3.4 2.5h17.2l-1.6 16.8L12 21.6l-7-2.3L3.4 2.5Z" fill="#E34F26" />
    <path
      d="M16.6 7.2H8.1l.3 3.2h7.9l-.6 6.2-3.7 1.1-3.7-1.1-.2-2.6h2.2l.1 1.2 1.6.4 1.6-.4.2-2.4H6.5L5.8 5.1h11l-.2 2.1Z"
      fill="#FFFFFF"
    />
  {:else if id === "css"}
    <path d="M3.4 2.5h17.2l-1.6 16.8L12 21.6l-7-2.3L3.4 2.5Z" fill="#2965F1" />
    <path
      d="M16.9 5.3H6.7l.2 2.1h7.7l-.2 2.1H7.5l.2 2.1h6.5l-.4 3-1.8.5-1.8-.5-.1-1.3H7.9l.2 2.9 3.9 1.2 3.9-1.2.9-11Z"
      fill="#FFFFFF"
    />
  {:else if id === "yaml"}
    <rect x="2" y="2.5" width="20" height="19" rx="4" fill="#3B1A2D" stroke="#F472B6" stroke-width="1.6" />
    <text
      x="12"
      y="16.4"
      text-anchor="middle"
      fill="#F9A8D4"
      font-family="Inter, Segoe UI, system-ui, sans-serif"
      font-size="11.5"
      font-weight="800"
    >Y!</text>
  {:else if id === "toml"}
    <path d="M7.5 4.2H4.2v15.6h3.3" stroke="#C084FC" stroke-width="2.2" stroke-linecap="square" />
    <path d="M16.5 4.2h3.3v15.6h-3.3" stroke="#C084FC" stroke-width="2.2" stroke-linecap="square" />
    <path d="M8.5 8h7M12 8v8.4" stroke="#E9D5FF" stroke-width="2.3" stroke-linecap="round" />
  {:else if id === "go"}
    <rect x="1.5" y="5" width="21" height="14" rx="5.5" fill="#00ADD8" />
    <text
      x="12"
      y="15.7"
      text-anchor="middle"
      fill="#FFFFFF"
      font-family="Inter, Segoe UI, system-ui, sans-serif"
      font-size="10.2"
      font-weight="900"
      font-style="italic"
      letter-spacing="-0.4"
    >GO</text>
  {:else if id === "markdown"}
    <rect x="2" y="4.5" width="20" height="15" rx="2.6" stroke="#CBD5E1" stroke-width="1.8" />
    <path
      d="M5.5 15V9l2.7 3.2L10.9 9v6M16.6 9v6M14.2 12.8l2.4 2.4 2.4-2.4"
      stroke="#E2E8F0"
      stroke-width="1.75"
      stroke-linecap="round"
      stroke-linejoin="round"
    />
  {:else if id === "diff"}
    <rect x="2.2" y="2.2" width="19.6" height="19.6" rx="4" fill="#1F241D" stroke="#64748B" stroke-width="1.5" />
    <path d="M12 6.2v5.6M9.2 9h5.6" stroke="#4ADE80" stroke-width="2" stroke-linecap="round" />
    <line x1="9.2" y1="16.2" x2="14.8" y2="16.2" stroke="#F87171" stroke-width="2" stroke-linecap="round" />
  {:else if id === "mermaid"}
    <rect x="2" y="2" width="20" height="20" rx="5" fill="#FF3670" />
    <path
      d="M5.4 7.6c2.6 0 4.6 1.5 5.8 3.9l.8 1.6.8-1.6c1.2-2.4 3.2-3.9 5.8-3.9v1.5c0 3.2-1.8 5.9-4.5 7.4L12 17.6l-2.1-1.1C7.2 15 5.4 12.3 5.4 9.1V7.6Z"
      fill="#FFFFFF"
    />
  {:else}
    <path
      d="M14 2.8H7a2 2 0 0 0-2 2v14.4a2 2 0 0 0 2 2h10a2 2 0 0 0 2-2V7.8l-5-5Z"
      stroke="#94A3B8"
      stroke-width="1.8"
      stroke-linejoin="round"
    />
    <path d="M14 2.8v5h5" stroke="#94A3B8" stroke-width="1.8" stroke-linejoin="round" />
    <path d="M8.5 12h7M8.5 16h5" stroke="#94A3B8" stroke-width="1.7" stroke-linecap="round" />
  {/if}
</svg>
