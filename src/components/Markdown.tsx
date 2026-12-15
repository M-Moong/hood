import ReactMarkdown, { type Components } from "react-markdown";

// 링크·이미지는 웹뷰 이동이나 외부 로드가 생기지 않게 글자로만 보여준다.
const components: Components = {
  a: ({ children }) => <span>{children}</span>,
  img: ({ alt }) => <span>{alt}</span>,
};

// 가로로 스크롤하는 코드 블록은 키보드로 잡을 수 있어야 한다.
const scrolling: Components = {
  ...components,
  pre: ({ children }) => <pre tabIndex={0}>{children}</pre>,
};

/** 원시 HTML은 렌더링하지 않는다(rehype-raw 없음, skipHtml). scrollCode: 코드 줄을 바꾸지 않는다. */
export function Markdown({ children, scrollCode }: { children: string; scrollCode?: boolean }) {
  return (
    <div className={scrollCode ? "markdown scroll-code" : "markdown"}>
      <ReactMarkdown skipHtml components={scrollCode ? scrolling : components}>
        {children}
      </ReactMarkdown>
    </div>
  );
}
