// Accesibilidad (Anexo O): foco atrapado en diálogos con restauración.

/**
 * Acción de Svelte: atrapa el foco dentro del nodo mientras esté activo y lo
 * devuelve al elemento anterior al desmontar. El cierre por Escape y por
 * fondo lo gestiona el componente contenedor.
 */
export function trapFocus(node: HTMLElement): { destroy(): void } {
  const previous = document.activeElement as HTMLElement | null;
  const selector =
    'a[href], button:not([disabled]), input:not([disabled]), select:not([disabled]), textarea:not([disabled]), [tabindex]:not([tabindex="-1"])';

  const focusables = (): HTMLElement[] =>
    Array.from(node.querySelectorAll<HTMLElement>(selector));

  const first = focusables()[0];
  (first ?? node).focus();

  function onKeydown(event: KeyboardEvent): void {
    if (event.key !== "Tab") return;
    const items = focusables();
    if (items.length === 0) return;
    const firstItem = items[0];
    const lastItem = items[items.length - 1];
    const active = document.activeElement;
    if (event.shiftKey && (active === firstItem || !node.contains(active))) {
      event.preventDefault();
      lastItem.focus();
    } else if (!event.shiftKey && active === lastItem) {
      event.preventDefault();
      firstItem.focus();
    }
  }

  node.addEventListener("keydown", onKeydown);
  return {
    destroy(): void {
      node.removeEventListener("keydown", onKeydown);
      previous?.focus();
    },
  };
}
