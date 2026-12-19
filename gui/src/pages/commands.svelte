<script lang="ts">
    import HDivider from "@/components/elements/HDivider.svelte"
    import Footer from "@/components/Footer.svelte"

    import { Notification, Space  } from '@svelteuidev/core';
    import { InfoCircled } from 'radix-icons-svelte';
</script>

<Space h="xl" />

<Notification title='Редактор команд ещё в разработке' icon={InfoCircled} color='blue' withCloseButton={false}>
    Пока команды настраиваются файлами: папка <b>commands/</b> рядом с ассистентом, в каждой подпапке лежит <b>command.yaml</b>.<br>
    Для каждой ОС (Windows / Linux / macOS) можно указать свою программу — подробности в <b>docs/CUSTOMIZE.md</b>.
</Notification>

<div style="text-align: center;margin-top: 25px;font-size: 90px;line-height: 1.2;">
    🐱
</div>

<HDivider />
<Footer />
