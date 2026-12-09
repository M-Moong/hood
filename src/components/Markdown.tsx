import ReactMarkdown, { type Components } from "react-markdown";

// 링크·이미지는 웹뷰 이동이나 외부 로드가 생기지 않게 글자로만 보여준다.
const components: Components = {
  a: ({ children }) => <span>{children}</span>,
  img: ({ alt }) => <span>{alt}</span>,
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
