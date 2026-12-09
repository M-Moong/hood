// e2e 빌드(`--features e2e`)는 별도 target 폴더에 만든다: 기본 빌드 산출물과 섞이지 않게.
export const app = new URL("../target/e2e/debug/hood", import.meta.url).pathname;
