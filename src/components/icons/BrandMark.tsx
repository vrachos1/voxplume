// The VoxPlume mark on its own, in the colour of the text around it.
import symbol from "../../assets/brand/symbol.svg";

const BrandMark = ({
  width,
  height,
  className = "",
}: {
  width?: number | string;
  height?: number | string;
  className?: string;
}) => (
  <span
    aria-hidden="true"
    className={`inline-block bg-current ${className}`}
    style={{
      width,
      height,
      mask: `url("${symbol}") center / contain no-repeat`,
    }}
  />
);

export default BrandMark;
