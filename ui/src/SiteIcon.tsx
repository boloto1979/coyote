import { useState } from "react";

export function SiteIcon({ url, name }: { url: string | null; name: string }) {
  const [failed, setFailed] = useState(false);
  if (!url || failed) {
    return (
      <span className="site-icon" aria-hidden="true">
        {name.charAt(0)}
      </span>
    );
  }
  return (
    <img
      className="site-icon"
      src={url}
      alt=""
      draggable={false}
      referrerPolicy="no-referrer"
      onError={() => setFailed(true)}
    />
  );
}
