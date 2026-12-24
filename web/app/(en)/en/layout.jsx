import Documento, { metadatos, vista } from '../../../componentes/Documento';

export const metadata = metadatos(true);
export const viewport = vista;
export default function Raiz({ children }) {
  return <Documento en={true}>{children}</Documento>;
}
