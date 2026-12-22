import { useCallback, useState, type FormEvent } from "react";
import { api } from "./api";
import { IconButton } from "./IconButton";
import { SiteIcon } from "./SiteIcon";
import { useLive } from "./useLive";
import { useText } from "./usePreferences";

export function SitesView({ onBack }: { onBack: () => void }) {
  const [address, setAddress] = useState("");
  const [adding, setAdding] = useState(false);
  const { t, error } = useText();
  const [failure, setFailure] = useState<unknown>(null);
  const report = useCallback((reason: unknown) => setFailure(reason), []);
  const sites = useLive(api.sites, report);

  const add = (event: FormEvent) => {
    event.preventDefault();
    setFailure(null);
    setAdding(true);
    api
      .addSite(address)
      .then(() => setAddress(""), report)
      .finally(() => setAdding(false));
  };

  return (
    <>
      <header>
        <IconButton icon="back" label={t("settings.back")} onClick={onBack} />
        <h1>{t("sites.title")}</h1>
      </header>
      <form onSubmit={add}>
        <input
          value={address}
          onChange={(event) => setAddress(event.target.value)}
          placeholder={t("sites.placeholder")}
          aria-label={t("sites.address")}
          autoFocus
          spellCheck={false}
        />
        <button type="submit" className="primary" disabled={adding || !address.trim()}>
          {t(adding ? "sites.adding" : "sites.add")}
        </button>
      </form>
      {failure !== null && (
        <p className="notice" role="status">
          {error(failure)}
        </p>
      )}
      <ul className="list">
        {sites?.map((site) => (
          <li key={site.id} className="site">
            <SiteIcon url={site.icon_url} name={site.name} />
            <div className="site-body">
              <strong>{site.name}</strong>
              <p>{site.last_error ? error(site.last_error) : new URL(site.feed_url).host}</p>
            </div>
            <IconButton
              icon="dismiss"
              label={t("sites.remove", { name: site.name })}
              onClick={() => void api.removeSite(site.id).catch(report)}
            />
          </li>
        ))}
      </ul>
    </>
  );
}
