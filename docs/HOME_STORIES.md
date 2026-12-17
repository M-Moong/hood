# 홈 화면 "실제 사건"의 출처

홈(`src/pages/Home.tsx`, 문구는 `src/i18n/ko.ts`의 `home.steps.*.story`)에 적은 사건의 근거. 2026-12-17에 페이지를 열어 확인했다.
문구를 고치면 아래 문장으로 뒷받침되는지 다시 본다. 개인 이름, 따라 할 수 있는 공격 방법은 화면에 쓰지 않는다.

## 1. 터미널: GitLab 2017

- GitLab 사후 보고서(당사자 발표, 2017-02-10) <https://about.gitlab.com/blog/postmortem-of-database-outage-of-january-31/>
  - "The outage was caused by an accidental removal of data from our primary database server."
  - "Unfortunately this process was executed on the primary instead." (보조 서버에서 하려던 데이터 폴더 삭제)
  - "engineer terminated the process a second or two after noticing their mistake, but at this point around 300 GB of data had already been removed."
  - "We also lost some production data that we were eventually unable to recover."
- InfoQ(보도) <https://www.infoq.com/news/2017/02/gitlab-outage-postmortem/>
  - "He had accidentally removed the primary database's data directory."
  - "The only option was to restore the LVM snapshot taken six hours before the incident started."

보고서는 사용한 명령 이름을 화면 문구의 근거로 삼을 만큼 적지 않는다. 화면의 "rm에는 휴지통이 없다"는 배운 명령과의 연결이지, 그때 rm을 쳤다는 서술이 아니다.

## 2. 로그: 75센트 (The Cuckoo's Egg), 1986

- Deseret News(보도, 1989-03-03) <https://www.deseret.com/1989/3/3/18797272/astronomer-cracks-spy-case-75-cent-accounting-error-started-hunt-for-the-hacker/>
  - "It all started with a 75-cent accounting error that Stoll noticed in the California laboratory's shared-time computer system accounts in August 1986."
  - "On Thursday, a West German official announced the arrests of three hackers who allegedly acquired sensitive military computer passwords and codes and sold them to the Soviets."
- The Harvard Crimson(보도, 1989-03-04) <https://www.thecrimson.com/article/1989/3/4/harvard-astronomer-breaks-spy-ring-pboston-a/>
  - "The astronomer originally started out in 1986 to find a 75-cent accounting error in his computer system."
- 참고: 당사자 논문(Communications of the ACM, 1988) <https://nsarchive.gwu.edu/sites/default/files/documents/5626281/Clifford-Stoll-Communications-of-the-ACM.pdf>
  - "We first suspected a break-in when one of LBL's computers reported an accounting error." (금액은 나오지 않는다)

## 3. 웹: First American, 2019

- KrebsOnSecurity(최초 보도, 2019-05-24) <https://krebsonsecurity.com/2019/05/first-american-financial-corp-leaked-hundreds-of-millions-of-title-insurance-records/>
  - "anyone who knew the URL for a valid document at the Web site could view other documents just by modifying a single digit in the link."
  - "The digitized records — including bank account numbers and statements, mortgage and tax records, Social Security numbers, wire transaction receipts, and drivers license images — were available without authentication to anyone with a Web browser."
- BankInfoSecurity(보도, 2021-06, SEC 명령 인용) <https://www.bankinfosecurity.com/first-american-financials-sec-breach-settlement-488000-a-16912>
  - "On Jan. 11, 2019, First American Financial's information security team finalized a report describing how during a manual penetration test, tit found that a user could increment the digits in a URL and see other documents in the system, according to the SEC." ("tit"는 원문 오타)
- 뉴욕주 금융서비스국(규제기관 발표, 2020-07-22. 당시에는 혐의) <https://www.dfs.ny.gov/reports_and_publications/press_releases/pr202007221>
  - "DFS alleges that First American exposed hundreds of millions of documents, millions of which contained consumers' sensitive personal information"

화면에는 "드러나 있었다"까지만 쓴다. 그 문서를 실제로 몇 명이 빼 갔는지는 쓰지 않는다.

## 4. SQL: TalkTalk, 2015

- BBC News(보도, 2016-10-05) <https://www.bbc.co.uk/news/business-37565367>
  - "TalkTalk has been fined a record £400,000 for poor website security which led to the theft of the personal data of nearly 157,000 customers."
  - "the attacker got hold of the customers' details by attacking three vulnerable web pages, using a well known hacking technique called SQL injection."
- TechCrunch(보도, 2016-10-06) <https://techcrunch.com/2016/10/06/uk-data-watchdog-issues-record-fine-for-isp-talktalks-2015-data-breach/>
  - "A 2015 data breach at UK ISP TalkTalk has landed the company with a £400,000 fine from the national data protection agency"
  - "Hackers used an SQL injection targeted at vulnerable webpages"
  - 감독기관(ICO) 발언 인용: "TalkTalk's failure to implement the most basic cyber security measures allowed hackers to penetrate TalkTalk's systems with ease."
