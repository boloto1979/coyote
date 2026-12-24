import { useEffect, useState } from "react";
import { api, subscribe, type Listening, type ListeningFailure } from "./api";

type Failures = Record<number, string>;

const NO_FAILURES: Failures = {};

function withoutRetried(failures: Failures, { article_id, journal }: Listening): Failures {
  if (!journal) return NO_FAILURES;
  if (!(article_id in failures)) return failures;
  const { [article_id]: _, ...others } = failures;
  return others;
}

export function useListening() {
  const [listening, setListening] = useState<Listening | null>(null);
  const [failures, setFailures] = useState(NO_FAILURES);

  useEffect(() => {
    const stopChanged = subscribe<Listening | null>("listening-changed", (status) => {
      setListening(status);
      if (status) setFailures((current) => withoutRetried(current, status));
    });
    const stopFailed = subscribe<ListeningFailure>("listening-failed", ({ article_id, code }) =>
      setFailures((current) => ({ ...current, [article_id]: code })),
    );
    api.listening().then(setListening, () => undefined);
    return () => {
      stopChanged();
      stopFailed();
    };
  }, []);

  return { listening, failures };
}
