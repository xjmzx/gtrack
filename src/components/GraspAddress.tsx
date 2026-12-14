import { useEffect, useState } from "react";
import { cn } from "../lib/cn";
import { shortId, type GraspAddress } from "../lib/grasp";

/** Where a push lands: the npub, shortened, and the server. Click copies the
 *  npub in full, since the short form is for recognising and not for using.
 *
 *  Grey throughout. An address is a fact about the remote, not a state, and
 *  colour here is kept for states. */
export function GraspAddressButton({ a, className }: { a: GraspAddress; className?: string }) {
  const [said, setSaid] = useState<string | null>(null);
  useEffect(() => {
    if (!said) return;
    const t = setTimeout(() => setSaid(null), 1500);
    return () => clearTimeout(t);
  }, [said]);
  return (
    <button
      onClick={() => {
        // A webview can refuse; say so rather than claim a copy.
        Promise.resolve()
          .then(() => navigator.clipboard.writeText(a.id))
          .then(() => setSaid("copied"), () => setSaid("copy failed"));
      }}
      title={`${a.id}${a.server ? `\non ${a.server}` : ""}\nClick to copy`}
      aria-label={`Copy ${a.id}`}
      className={cn(
        "min-w-0 truncate rounded px-1 text-[11px] font-mono text-fg/60 hover:text-fg hover:bg-fg/10 transition-colors",
        className,
      )}
    >
      {said ?? (
        <>
          {shortId(a.id)}
          {a.server && <span className="text-muted"> · {a.server}</span>}
        </>
      )}
    </button>
  );
}
