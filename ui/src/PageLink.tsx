import { type ReactNode, useCallback } from "react";
import type { PageName } from "./study";
import { useStudy } from "./useStudy";

interface PageLinkProps {
  to: PageName;
  id?: string | undefined;
  className: string;
  label?: string;
  isCurrent?: boolean;
  children: ReactNode;
}

export function PageLink({ to, id, className, label, isCurrent, children }: PageLinkProps) {
  const { dispatch } = useStudy();
  const open = useCallback(() => {
    dispatch({ type: "open", page: { name: to, id } });
  }, [dispatch, to, id]);

  return (
    <button
      type="button"
      className={className}
      aria-label={label}
      title={label}
      aria-current={isCurrent === true ? "page" : undefined}
      onClick={open}
    >
      {children}
    </button>
  );
}
