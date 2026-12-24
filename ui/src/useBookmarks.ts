import { useEffect, useState } from "react";
import { api, subscribe, type Bookmark } from "./api";

export function useBookmarks(onError: (error: unknown) => void): Bookmark[] {
  const [bookmarks, setBookmarks] = useState<Bookmark[]>([]);

  useEffect(() => {
    api.bookmarks().then(setBookmarks, onError);
    return subscribe<Bookmark[]>("bookmarks-changed", setBookmarks);
  }, [onError]);

  return bookmarks;
}
