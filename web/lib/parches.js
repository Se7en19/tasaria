// Sustituye a next/dist/build/polyfills/polyfill-module (ver next.config.mjs).
// URL.canParse llegó en Safari 17 y Next todavía admite Safari 16.4.
if (!URL.canParse) URL.canParse = (url, base) => { try { return !!new URL(url, base); } catch { return false; } };
