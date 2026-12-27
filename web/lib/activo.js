// Dirección con huella para los archivos de landing/ (ver next.config.mjs).
export const activo = (ruta) => `${ruta}?v=${process.env.HUELLA}`;
