import { useCallback, useEffect, useState } from "react";
import { subscribe } from "./api";

export function useLive<T>(load: () => Promise<T>, onError: (error: unknown) => void) {
  const [value, setValue] = useState<T>();
  const reload = useCallback(() => {
    load().then(setValue, onError);
  }, [load, onError]);

  useEffect(() => {
    reload();
    return subscribe("news-changed", reload);
  }, [reload]);

  return value;
}
