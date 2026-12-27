import {
  useIndexedStore,
} from '../useIndexedDb';
import {
  type CardState,
  isCardDue,
  getNewCardState,
  getNextState,
} from '../sm2';

export type {
  CardState,
};

export {
  isCardDue,
};

export function useGlossaryReviewStore () {
  const store = useIndexedStore<CardState>('glossary-reviews');

  async function getCardStates (
    urls: string[],
  ): Promise<Map<string, CardState>> {
    const result = new Map<string, CardState>();

    for (const url of urls) {
      const state = await store.get(url);

      if (state) result.set(url, state);
    }

    return result;
  }

  async function reviewEntry (url: string, quality: number): Promise<CardState> {
    const current = (await store.get(url)) ?? getNewCardState();
    const next = getNextState(current, quality);

    await store.set(url, next);

    return next;
  }

  return {
    getCardStates,
    reviewEntry,
  };
}
