import { useEffect, useState } from "react";
import { api, subscribe, type Listening, type ListeningFailure } from "./api";

export function useListening() {
  const [listening, setListening] = useState<Listening | null>(null);
  const [failure, setFailure] = useState<ListeningFailure | null>(null);

  useEffect(() => {
    const stopChanged = subscribe<Listening | null>("listening-changed", (status) => {
      setListening(status);
      if (status) setFailure(null);
    });
    const stopFailed = subscribe<ListeningFailure>("listening-failed", setFailure);
    api.listening().then(setListening, () => undefined);
    return () => {
      stopChanged();
      stopFailed();
    };
  }, []);

  return { listening, failure };
}
