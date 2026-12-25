import ReactMarkdown, { type Components } from "react-markdown";

// 링크·이미지는 웹뷰 이동이나 외부 로드가 생기지 않게 글자로만 보여준다.
const components: Components = {
  a: ({ children }) => <span>{children}</span>,
  img: ({ alt }) => <span>{alt}</span>,
  // 코드 블록은 줄을 바꾸지 않고 좁으면 가로로 스크롤하므로 키보드로 잡을 수 있어야 한다.
  pre: ({ children }) => <pre tabIndex={0}>{children}</pre>,
};

/** 원시 HTML은 렌더링하지 않는다(rehype-raw 없음, skipHtml). */
export function Markdown({ children }: { children: string }) {
  return (
    <div className="markdown">
      <ReactMarkdown skipHtml components={components}>
        {children}
      </ReactMarkdown>
    </div>
  );
}

/** 한 줄 문구(목표, HoodMan 한마디): `백틱` 짝만 코드 모양으로 바꾸고 나머지 글자는 그대로 둔다. */
export function Inline({ children }: { children: string }) {
  return (
    <span className="inline-code">
      {children.split(/`([^`]+)`/).map((part, i) => (i % 2 ? <code key={i}>{part}</code> : part))}
    </span>
  );
}
