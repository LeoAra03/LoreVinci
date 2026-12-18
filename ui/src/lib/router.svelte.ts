// Router mínimo por fragmento (#/ruta). Sin dependencias: las rutas de la
// aplicación son fijas y el navegador mantiene el historial.

export const ROUTES: { id: string; label: string }[] = [
  { id: "home", label: "Inicio" },
  { id: "library", label: "Biblioteca" },
  { id: "studio", label: "Estudio" },
  { id: "studio-chapter", label: "Capítulo" },
  { id: "mundo-rol", label: "MundoRol" },
  { id: "play", label: "Función" },
  { id: "codex", label: "Códex" },
  { id: "world-forge", label: "Forja de mundos" },
  { id: "import", label: "Importar" },
  { id: "settings", label: "Ajustes" },
  { id: "status", label: "Estado local" },
];

function fromHash(): string {
  const id = window.location.hash.replace(/^#\/?/, "");
  return ROUTES.some((r) => r.id === id) ? id : "home";
}

export const router = $state({ route: "home" });

export function syncRoute(): void {
  router.route = fromHash();
}

export function navigate(id: string): void {
  window.location.hash = `#/${id}`;
  router.route = id;
}
