import { render } from '@testing-library/svelte';
import { describe, expect, it } from 'vitest';
import ProviderIcon from './ProviderIcon.svelte';

describe('ProviderIcon', () => {
  it('reuses the Claude mark for Claude account cards', () => {
    const claude = render(ProviderIcon, { providerId: 'claude' });
    const account = render(ProviderIcon, { providerId: 'claude@1234abcd' });

    expect(account.container.innerHTML).toBe(claude.container.innerHTML);
  });
});
