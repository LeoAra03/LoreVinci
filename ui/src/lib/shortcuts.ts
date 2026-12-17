// Atajos de teclado (§8 del encargo).
//
// Implementados en F1: Alt+Arriba/Abajo cambia la escala de texto y Escape
// cierra la capa superior. El resto (Ctrl+K, Ctrl+S, F11, Ctrl+Shift+F) se
// documenta en Ajustes y se cablea con las rutas que los usan.

export interface ShortcutHandlers {
  scaleUp(): void;
  scaleDown(): void;
}

export function handleGlobalKeys(
  event: KeyboardEvent,
  handlers: ShortcutHandlers,
): void {
  if (event.altKey && !event.ctrlKey && !event.metaKey) {
    if (event.key === "ArrowUp") {
      event.preventDefault();
      handlers.scaleUp();
    } else if (event.key === "ArrowDown") {
      event.preventDefault();
      handlers.scaleDown();
    }
  }
}
