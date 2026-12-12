<script lang="ts">
	import { DragDropProvider, DragOverlay } from '@dnd-kit/svelte';
	import { isSortable } from '@dnd-kit/svelte/sortable';
	import { PointerActivationConstraints, PointerSensor } from '@dnd-kit/dom';
	import ReorderableMod from './ReorderableMod.svelte';
	import type { ListItem, ProfileMod, QueryModsArgsWithoutMax } from '$lib/types';
	import type { Snippet } from 'svelte';
	import VirtualList from '../ui/VirtualList.svelte';
	import ProfileModListItemNoContext from '../mod-list/ProfileModListItemNoContext.svelte';

	type Props = {
		items: ListItem[];
		mod: Snippet<[{ mod: ProfileMod; index: number }]>;
		queryArgs: QueryModsArgsWithoutMax;
		onmove?: (item: ListItem, fromIndex: number, toIndex: number) => void;
		reorderable?: boolean;
	};

	let { items = $bindable(), mod, queryArgs, onmove, reorderable = true }: Props = $props();

	let hovering: ListItem | null = $state(null);

	let virtualList: VirtualList<ListItem, string> | null = $state(null);

	function itemId(item: ListItem) {
		return item.type === 'folder' ? item.folder.id : item.mod.data.uuid;
	}

	function onDragOver(event: any) {
		const { source, target } = event.operation;

		if (!isSortable(source) || !isSortable(target) || source.id === target.id) {
			return;
		}

		const fromIndex = items.findIndex((item) => itemId(item) === source.id);
		const toIndex = items.findIndex((item) => itemId(item) === target.id);

		if (fromIndex === -1 || toIndex === -1) {
			return;
		}

		const newItems = [...items];
		const [removed] = newItems.splice(fromIndex, 1);
		newItems.splice(toIndex, 0, removed);
		items = newItems;

		onmove?.(removed, fromIndex, toIndex);
	}

	$effect(() => {
		JSON.stringify(queryArgs);
		virtualList?.scrollTo(0);
	});
</script>

<DragDropProvider
	{onDragOver}
	sensors={(defaults) => [
		...defaults.filter((sensor) => sensor !== PointerSensor),
		PointerSensor.configure({
			activationConstraints: [new PointerActivationConstraints.Distance({ value: 6 })]
		})
	]}
>
	<VirtualList {items} rowId={(item) => itemId(item)} bind:this={virtualList}>
		{#snippet children({ item, index })}
			{@const hovered = item === hovering}

			{#if item.type === 'folder'}
				<!-- <ReorderableFolder folder={item.folder} {index} {hovered} /> -->
			{:else}
				<ReorderableMod mod={item.mod} {index} {hovered} disabled={!reorderable}>
					{@render mod({ mod: item.mod, index })}
				</ReorderableMod>
			{/if}
		{/snippet}
	</VirtualList>

	<DragOverlay dropAnimation={{ duration: 150, easing: 'cubic-bezier(0.33, 1, 0.68, 1)' }}>
		{#snippet children(source)}
			<ProfileModListItemNoContext mod={source.data.mod} />
		{/snippet}
	</DragOverlay>
</DragDropProvider>
