<script lang="ts">
    import SearchBar from "@/components/elements/SearchBar.svelte"
    import Orb from "@/components/elements/Orb.svelte"
    import HDivider from "@/components/elements/HDivider.svelte"
    import Stats from "@/components/elements/Stats.svelte"
    import Footer from "@/components/Footer.svelte"

    import { Notification, Space, Button } from '@svelteuidev/core'
    import { InfoCircled } from 'radix-icons-svelte'
    import { onMount, onDestroy } from 'svelte'

    onMount(async () => {
        document.body.classList.add('assist-page');
	});

    onDestroy(async () => {
        document.body.classList.remove('assist-page');
	});

    import { is_listening } from "@/stores"
    import { startListening } from "@/functions"
    let is_listening__val: boolean;
    is_listening.subscribe(value => {
        is_listening__val = value;
    });
</script>

<HDivider />
{#if !is_listening__val}
<Notification title='Мурзик не запущен' icon={InfoCircled} color='cyan' withCloseButton={false}>
В данный момент ассистент не прослушивает команды.<br />
Нажмите «Запустить Мурзика». Если он не стартует — загляните в
<a href="/settings">настройки</a> и откройте папку с логами.
<Space h="sm" />
<Button color="lime" radius="md" size="xs" uppercase on:click={startListening}>Запустить Мурзика</Button>
</Notification>
<Orb active={false} />
{:else}
<Orb active={true} />
{/if}
<HDivider no_margin />
<Stats />
<Footer />


<!-- 
<Title order={1}>This is h1 title</Title>
<Title order={1} variant='gradient' gradient={{from: 'blue', to: 'red', deg: 45}}>This is h1 title with a twist</Title>

<Menu>
  <Button slot="control" variant="gradient" gradient={{ from: 'blue', to: 'teal', deg: 50 }} radius="md" size="md">Toggle Menu</Button>
    <Menu.Label>Application</Menu.Label>
    <Menu.Item icon={Gear}>Settings</Menu.Item>
    <Menu.Item icon={ChatBubble}>Messages</Menu.Item>
    <Menu.Item icon={Camera}>Gallery</Menu.Item>
    <Menu.Item icon={MagnifyingGlass}>
        <svelte:fragment slot='rightSection'>
            <Text size="xs" color="dimmed">⌘K</Text>
        </svelte:fragment>
        Search
    </Menu.Item>

    <Divider />

    <Menu.Label>Danger zone</Menu.Label>
    <Menu.Item icon={Width}>Transfer my data</Menu.Item>
    <Menu.Item color="red" icon={Trash}>Delete my account</Menu.Item>
</Menu>

<Checkbox bind:checked={checked} label="I agree to sell my privacy" />
{checked}
{#if checked}
YEP!
{/if} -->