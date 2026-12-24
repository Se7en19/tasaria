'use client';
import { useEffect, useRef } from 'react';
import { rayas } from '../lib/rayas';

export default function Fondo() {
  const lienzo = useRef(null);
  useEffect(() => rayas(lienzo.current), []);
  return <canvas className="fondo" ref={lienzo} aria-hidden="true" />;
}
