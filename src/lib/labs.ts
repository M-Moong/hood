import { useQuery } from "@tanstack/react-query";
import { listLabs } from "./api";

export const useLabs = () => useQuery({ queryKey: ["labs"], queryFn: listLabs });
