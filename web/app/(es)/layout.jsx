import Documento, { metadatos, vista } from '../../componentes/Documento';

export const metadata = metadatos(false);
export const viewport = vista;
export default function Raiz({ children }) {
  return <Documento en={false}>{children}</Documento>;
}
