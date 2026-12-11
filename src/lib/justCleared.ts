import { create } from "zustand";

/** 방금 클리어한 스테이지 id. 진행 화면의 CLEAR 도장 모션이 읽고 비울 값. */
/** `first`: 처음 깬 것인지. 다시 깬 것이면 다음 스테이지는 이미 풀려 있다. */
export const useJustCleared = create<{ id: string | null; first: boolean }>(() => ({
  id: null,
  first: false,
}));
