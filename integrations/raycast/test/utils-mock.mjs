// SPDX-License-Identifier: MIT
// A stand-in for `@raycast/utils`: the test sets what the hook answers, and reads what the
// command gave it.
export const hook = { answer: { isLoading: true }, load: undefined };

export function usePromise(load) {
  hook.load = load;
  return hook.answer;
}
