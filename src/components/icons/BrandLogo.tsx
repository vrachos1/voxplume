// The VoxPlume mark, ink on light and white on dark.
import logo from "../../assets/brand/logo.svg";
import reversed from "../../assets/brand/logo-reversed.svg";

const BrandLogo = () => (
  <>
    <img src={logo} alt="VoxPlume" className="h-9 w-[150px] brand-light" />
    <img src={reversed} alt="VoxPlume" className="h-9 w-[150px] brand-dark" />
  </>
);

export default BrandLogo;
