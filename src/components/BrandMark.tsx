export function BrandMark() {
  return (
    <div className="brand__mark brand__mark--collapse" aria-hidden="true">
      <svg viewBox="0 0 1024 1024" role="presentation">
        <defs>
          <linearGradient id="brand-iris" x1="0" y1="0" x2="1" y2="1">
            <stop offset="0" stopColor="#a78bfa" />
            <stop offset="0.52" stopColor="#f472b6" />
            <stop offset="1" stopColor="#60a5fa" />
          </linearGradient>
        </defs>
        <rect width="1024" height="1024" rx="224" fill="#0d0c12" />
        <g
          fill="none"
          stroke="url(#brand-iris)"
          strokeWidth="82"
          strokeLinecap="round"
        >
          <path d="M250 438 V250 H438" />
          <path d="M586 250 H774 V438" />
          <path d="M774 586 V774 H586" />
          <path d="M438 774 H250 V586" />
        </g>
        <rect
          x="448"
          y="448"
          width="128"
          height="128"
          rx="20"
          fill="url(#brand-iris)"
        />
      </svg>
    </div>
  );
}
