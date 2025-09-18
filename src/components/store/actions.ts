import { CaseReducer, nanoid, PayloadAction } from '@reduxjs/toolkit';
import { TRoute } from '../modle';
import { TDomainStore } from './models';

export const addRoute: CaseReducer<
  TDomainStore,
  PayloadAction<void>
> = (state, action) => {
  const routeNew: TRoute = {
    key: nanoid(),
    id: nanoid(),
    dest: "192.168.0.0",
    mask: "255.255.255.0",
    nextHop: "192.168.0.1",
    interfaceId: "1",
    proto: "3",
    action: 1,
  };
  state.routeData.push(routeNew);
};
