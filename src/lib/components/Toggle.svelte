<script lang="ts">
	let { checked = $bindable(false), disabled = false, onchange }: {
		checked?: boolean;
		disabled?: boolean;
		onchange?: () => void;
	} = $props();
</script>

<label class="toggle" class:disabled>
	<input
		type="checkbox"
		bind:checked
		{disabled}
		onchange={onchange}
		class="sr-only peer"
	/>
	<div class="slider"></div>
</label>

<style>
	.toggle {
		position: relative;
		display: inline-flex;
		align-items: center;
		cursor: pointer;
	}

	.toggle.disabled {
		cursor: not-allowed;
		opacity: 0.5;
	}

	.slider {
		width: 2.75rem;
		height: 1.5rem;
		background-color: var(--color-border);
		border-radius: 9999px;
		transition: background-color 0.2s;
	}

	.slider::after {
		content: '';
		position: absolute;
		top: 2px;
		left: 2px;
		width: 1.25rem;
		height: 1.25rem;
		background-color: var(--color-surface);
		border: 1px solid var(--color-border);
		border-radius: 9999px;
		transition: transform 0.2s;
	}

	.peer:checked ~ .slider {
		background-color: var(--color-primary);
	}

	.peer:checked ~ .slider::after {
		transform: translateX(1.25rem);
		border-color: var(--color-surface);
	}

	.peer:focus ~ .slider {
		box-shadow: 0 0 0 4px var(--focus-ring-primary);
	}
</style>
