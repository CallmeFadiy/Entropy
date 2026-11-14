import { type ButtonHTMLAttributes } from "react";

type Variant = "primary" | "ghost" | "icon" | "danger";

interface ButtonProps extends ButtonHTMLAttributes<HTMLButtonElement> {
  variant?: Variant;
}

export function Button({ variant = "ghost", className = "", ...props }: ButtonProps) {
  return <button className={`btn btn--${variant} ${className}`} {...props} />;
}
