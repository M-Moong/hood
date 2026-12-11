import { create } from "zustand";

/** 방금 클리어한 스테이지 id. 진행 화면의 CLEAR 도장 모션이 읽고 비울 값. */
export const useJustCleared = create<{ id: string | null }>(() => ({ id: null }));
