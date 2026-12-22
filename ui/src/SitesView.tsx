import { useCallback, useState, type FormEvent } from "react";
import { api } from "./api";
import { IconButton } from "./IconButton";
import { errorMessage } from "./messages";
import { SettingsSection } from "./SettingsSection";
import { SiteIcon } from "./SiteIcon";
import { useLive } from "./useLive";

export function SitesView({ onBack }: { onBack: () => void }) {
  const [address, setAddress] = useState("");
  const [adding, setAdding] = useState(false);
  const [notice, setNotice] = useState("");
  const report = useCallback((error: unknown) => setNotice(errorMessage(error)), []);
  const sites = useLive(api.sites, report);

  const add = (event: FormEvent) => {
    event.preventDefault();
    setNotice("");
    setAdding(true);
    api
      .addSite(address)
      .then(() => setAddress(""), report)
      .finally(() => setAdding(false));
  };

  return (
    <>
      <header>
        <IconButton icon="back" label="Voltar" onClick={onBack} />
        <h1>Meus sites</h1>
      </header>
      <form onSubmit={add}>
        <input
          value={address}
          onChange={(event) => setAddress(event.target.value)}
          placeholder="Cole o endereço do site"
          aria-label="Endereço do site"
          autoFocus
          spellCheck={false}
        />
        <button type="submit" className="primary" disabled={adding || !address.trim()}>
          {adding ? "Buscando…" : "Adicionar"}
        </button>
      </form>
      {notice && (
        <p className="notice" role="status">
          {notice}
        </p>
      )}
      <ul className="list">
        {sites?.map((site) => (
          <li key={site.id} className="site">
            <SiteIcon url={site.icon_url} name={site.name} />
            <div className="card-body">
              <strong>{site.name}</strong>
              <p>{site.last_error ? errorMessage(site.last_error) : new URL(site.feed_url).host}</p>
            </div>
            <IconButton
              icon="close"
              label={`Remover ${site.name}`}
              onClick={() => void api.removeSite(site.id).catch(report)}
            />
          </li>
        ))}
      </ul>
      <SettingsSection onError={report} />
    </>
  );
}
