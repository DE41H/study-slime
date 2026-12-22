import { type ComponentProps, type ReactNode, useCallback } from "react";
import type { PageName } from "./study";
import { useStudy } from "./useStudy";

interface PageLinkProps extends Pick<
  ComponentProps<"button">,
  "draggable" | "onDragStart" | "onDragEnd"
> {
  to: PageName;
  id?: number | undefined;
  className: string;
  label?: string;
  isCurrent?: boolean;
  children: ReactNode;
}

export function PageLink({
  to,
  id,
  className,
  label,
  isCurrent,
  children,
  ...dragging
}: PageLinkProps) {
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
      {...dragging}
    >
      {children}
    </button>
  );
}
