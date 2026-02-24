import { TNetwork, TRoute } from "../modle";

export type TDomainStore = {
  /**页面状态 */
  status: 'idle' | 'loading' | 'succeeded' | 'failed';
  loadingCount: number;
  routeData: TRoute[];
  interfaceData: TNetwork[];
  pngArray?: Uint8Array;
  pngData?: string;
}
