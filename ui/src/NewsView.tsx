import { useCallback, useState } from "react";
import { api } from "./api";
import { ArticleCard } from "./ArticleCard";
import { IconButton } from "./IconButton";
import { errorMessage } from "./messages";
import { useListening } from "./useListening";
import { useLive } from "./useLive";

export function NewsView({ onManageSites }: { onManageSites: () => void }) {
  const [notice, setNotice] = useState("");
  const [refreshing, setRefreshing] = useState(false);
  const report = useCallback((error: unknown) => setNotice(errorMessage(error)), []);
  const articles = useLive(api.articles, report);
  const sites = useLive(api.sites, report);
  const { listening, failure } = useListening();
  const broken = sites?.filter((site) => site.last_error).length ?? 0;

  const refresh = () => {
    setNotice("");
    setRefreshing(true);
    api
      .refresh()
      .catch(report)
      .finally(() => setRefreshing(false));
  };

  return (
    <>
      <header>
        <h1>Novidades</h1>
        <IconButton icon="refresh" label="Atualizar" onClick={refresh} disabled={refreshing} busy={refreshing} />
        <IconButton icon="sites" label="Meus sites" onClick={onManageSites} />
        <IconButton icon="close" label="Fechar" onClick={() => void api.hide()} />
      </header>
      {notice && (
        <p className="notice" role="status">
          {notice}
        </p>
      )}
      {broken > 0 && (
        <button type="button" className="notice" onClick={onManageSites}>
          {broken === 1 ? "1 site com problema" : `${broken} sites com problema`}
        </button>
      )}
      {articles && articles.length > 0 && (
        <section className="list">
          {articles.map((article) => (
            <ArticleCard
              key={article.id}
              article={article}
              listening={listening?.article_id === article.id ? listening : null}
              failureCode={failure?.article_id === article.id ? failure.code : null}
              onListen={(id) => void api.listen(id).catch(report)}
              onDismiss={(id) => void api.dismiss(id).catch(report)}
              onOpen={(id) => void api.open(id).catch(report)}
            />
          ))}
        </section>
      )}
      {articles?.length === 0 && sites && (
        <section className="empty">
          <h2>{sites.length ? "Tudo em dia" : "Nenhum site ainda"}</h2>
          {sites.length ? (
            <button type="button" onClick={() => void api.hide()}>
              Fechar
            </button>
          ) : (
            <button type="button" className="primary" onClick={onManageSites}>
              Adicionar site
            </button>
          )}
        </section>
      )}
    </>
  );
}
