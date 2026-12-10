// 실제 트랙·미션 이름, 상태는 가짜.
const P={check:'<path d="M20 6 9 17l-5-5"/>',lock:'<rect x="3" y="11" width="18" height="11" rx="2"/><path d="M7 11V7a5 5 0 0 1 10 0v4"/>',term:'<path d="m7 11 2-2-2-2M11 13h4"/><rect x="3" y="3" width="18" height="18" rx="2"/>',
home:'<path d="m3 10 9-7 9 7v10a1 1 0 0 1-1 1h-5v-7H9v7H4a1 1 0 0 1-1-1z"/>',book:'<path d="M12 7v14M3 18a1 1 0 0 1-1-1V4a1 1 0 0 1 1-1h5a4 4 0 0 1 4 4 4 4 0 0 1 4-4h5a1 1 0 0 1 1 1v13a1 1 0 0 1-1 1h-6a3 3 0 0 0-3 3 3 3 0 0 0-3-3z"/>',trend:'<path d="M16 7h6v6"/><path d="m22 7-8.5 8.5-5-5L2 17"/>',gear:'<circle cx="12" cy="12" r="3"/><circle cx="12" cy="12" r="8"/><path d="M12 1v3M12 20v3M1 12h3M20 12h3"/>'};
const icon=n=>`<svg viewBox="0 0 24 24" aria-hidden="true">${P[n]}</svg>`;
const NAME={solo:"혼자 완료",assisted:"도움받아 완료",open:"도전 가능",locked:"잠김"};
const ICON={solo:"check",assisted:"check",open:"term",locked:"lock"};
const state=s=>`<span class="state ${s}">${icon(ICON[s])}${NAME[s]}</span>`;
const m=(label,title,min,s,boss)=>({label,title,min,s,boss});
const STAGES=[m("STAGE 01","나는 누구인가",3,"solo"),m("STAGE 02","숨긴 쪽지 찾기",5,"assisted"),m("STAGE 03","보고서 옮기기",5,"solo"),m("STAGE 04","백업하고 지우기",5,"open"),m("STAGE 05","허술한 파일 찾기",5,"locked"),m("STAGE 06","권한 잠그기",5,"locked"),m("BOSS STAGE","찾고 잠그기",5,"open",true)];
const TERM={title:"터미널",desc:"내가 어디 있는지 알고, 파일을 다루고, 권한을 읽고 잠급니다.",done:3,total:6};
const SOON=[["로그 읽기","남은 기록에서 누가 무엇을 했는지 찾아냅니다."],["웹 기초","브라우저와 서버가 무엇을 주고받는지 봅니다."],["SQL 인젝션","입력이 명령으로 바뀌는 순간과 막는 법을 배웁니다."]];
const NOTE="이미 안다면 도전하세요. 통과하면 트랙을 건너뜁니다.";
const seg=()=>`<div class="seg" role="img" aria-label="터미널 트랙 진행 3/6">${STAGES.filter(x=>!x.boss).map(x=>`<i class="${x.s}"></i>`).join("")}</div>`;
function shell(html){
  document.head.append(...document.querySelectorAll("style")); // body를 갈아끼워도 시안 CSS 유지
  const items=[["home","홈"],["term","미션"],["book","도감"],["trend","진행"],["gear","설정"]];
  document.body.innerHTML=`<nav><img src="../../public/hoodman-icon.svg" alt="Hood">${items.map(([i,t])=>`<a class="${t=="진행"?"on":""}">${icon(i)}<span>${t}</span></a>`).join("")}</nav>
  <div class="col"><div class="bar"><span>Hood</span><span>/</span><b>진행도</b></div><main><h1>진행도</h1>${html}</main></div>`;
}
