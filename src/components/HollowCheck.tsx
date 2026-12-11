/** 속이 빈 체크: 윤곽선만 그린다. */
export function HollowCheck({ className }: { className?: string }) {
  return (
    <svg
      viewBox="0 0 24 24"
      className={className}
      fill="none"
      stroke="currentColor"
      strokeWidth="2"
      strokeLinejoin="round"
      aria-hidden
    >
      <path d="M2.5 12.5 6 9l3.5 3.5L18 4l3.5 3.5-12 12Z" />
    </svg>
  );
}
