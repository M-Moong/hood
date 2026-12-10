import { Slot } from "@radix-ui/react-slot";
import { cva, type VariantProps } from "class-variance-authority";
import * as React from "react";
import { cn } from "@/lib/utils";

const buttonVariants = cva(
  "inline-flex items-center justify-center gap-2 rounded-md text-[0.8125rem] font-medium transition-colors focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-accent disabled:opacity-50",
  {
    variants: {
      variant: {
        default: "bg-accent-solid text-white hover:bg-accent-solid-hover",
        ghost: "text-secondary hover:bg-raised hover:text-primary",
        danger: "border-2 border-accent text-danger hover:bg-accent/15",
        outline: "border border-control text-primary hover:bg-raised",
      },
      size: { default: "h-8 px-3", icon: "size-8", lg: "h-12 px-6 text-[1rem] font-semibold" },
    },
    defaultVariants: { variant: "default", size: "default" },
  },
);

export interface ButtonProps
  extends React.ButtonHTMLAttributes<HTMLButtonElement>, VariantProps<typeof buttonVariants> {
  asChild?: boolean;
  ref?: React.Ref<HTMLButtonElement>;
}

export function Button({ className, variant, size, asChild, ...props }: ButtonProps) {
  const Comp = asChild ? Slot : "button";
  return <Comp className={cn(buttonVariants({ variant, size }), className)} {...props} />;
}
