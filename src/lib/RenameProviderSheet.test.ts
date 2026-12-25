import { cleanup, fireEvent, render, screen, waitFor } from '@testing-library/svelte';
import { afterEach, describe, expect, it, vi } from 'vitest';
import RenameProviderSheet from './RenameProviderSheet.svelte';

afterEach(cleanup);

describe('rename provider sheet', () => {
  it('starts with the stored rename selected and submits the edited value', async () => {
    const onRename = vi.fn();
    render(RenameProviderSheet, {
      initialValue: 'Work',
      onRename,
      onCancel: vi.fn(),
    });

    const input = screen.getByRole('textbox', { name: 'Name' });
    await waitFor(() => expect(input).toHaveFocus());
    expect(input).toHaveValue('Work');
    await fireEvent.input(input, { target: { value: 'Personal' } });
    await fireEvent.click(screen.getByRole('button', { name: 'Rename' }));
    expect(onRename).toHaveBeenCalledWith('Personal');
  });

  it('keeps keyboard focus inside the dialog, starting from the name field', async () => {
    render(RenameProviderSheet, { initialValue: 'Work', onRename: vi.fn(), onCancel: vi.fn() });
    const input = screen.getByRole('textbox', { name: 'Name' });
    const confirm = screen.getByRole('button', { name: 'Rename' });
    expect(screen.getByRole('dialog', { name: 'Rename Card' })).toHaveAccessibleDescription(
      'Leave the name empty to go back to the default.',
    );

    await waitFor(() => expect(input).toHaveFocus());
    await fireEvent.keyDown(input, { key: 'Tab', shiftKey: true });
    expect(confirm).toHaveFocus();
    await fireEvent.keyDown(confirm, { key: 'Tab' });
    expect(input).toHaveFocus();
  });

  it('returns an empty name for reset and cancels with Escape', async () => {
    const onRename = vi.fn();
    const onCancel = vi.fn();
    render(RenameProviderSheet, { initialValue: '', onRename, onCancel });

    await fireEvent.click(screen.getByRole('button', { name: 'Rename' }));
    expect(onRename).toHaveBeenCalledWith('');
    await fireEvent.keyDown(screen.getByRole('dialog'), { key: 'Escape' });
    expect(onCancel).toHaveBeenCalledOnce();
  });
});
