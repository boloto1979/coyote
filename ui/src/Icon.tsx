import settings from "../../assets/icons/ajustes.svg";
import forward from "../../assets/icons/avancar.svg";
import open from "../../assets/icons/abrir.svg";
import resume from "../../assets/icons/continuar.svg";
import listen from "../../assets/icons/ouvir.svg";
import stop from "../../assets/icons/parar.svg";
import dismiss from "../../assets/icons/passar.svg";
import pause from "../../assets/icons/pausar.svg";
import skip from "../../assets/icons/pular.svg";
import restart from "../../assets/icons/recomecar.svg";
import select from "../../assets/icons/seletor.svg";
import back from "../../assets/icons/voltar.svg";

const SOURCES = {
  settings,
  forward,
  open,
  resume,
  restart,
  listen,
  stop,
  dismiss,
  pause,
  skip,
  select,
  back,
};

export type IconName = keyof typeof SOURCES;

export function Icon({ name }: { name: IconName }) {
  const mask = `url("${SOURCES[name]}")`;
  return (
    <span className="icon" aria-hidden="true" style={{ maskImage: mask, WebkitMaskImage: mask }} />
  );
}
