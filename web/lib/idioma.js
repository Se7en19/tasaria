'use client';
import { usePathname } from 'next/navigation';

// La versión en inglés vive en /en/. t('español', 'english').
export function useT() {
  const en = usePathname().startsWith('/en');
  return (es, ing) => (en ? ing : es);
}
