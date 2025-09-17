import { createAsyncThunk, nanoid } from '@reduxjs/toolkit';
import { TNetwork, TRoute } from '../modle';
import { invoke } from '@tauri-apps/api';

export const getNetwork = createAsyncThunk(
  `/getNetwork`,
  async (params: void, thunkAPI) => {
    const network: TNetwork[] = await invoke("get_network");
    network.sort(
      (n1, n2) => parseInt(n1.interfaceId) - parseInt(n2.interfaceId)
    );
    return network.map((n) => {
      return { ...n, key: n.name };
    });
  },
);

export const getRoute = createAsyncThunk(
  `/getRoute`,
  async (params: void, thunkAPI) => {
    const network: TRoute[] = await invoke("get_route");
    network.sort((n1, n2) => parseInt(n1.interfaceId) - parseInt(n2.interfaceId))

    return network.map(n => {
      let id = nanoid();
      return { ...n, key: id, id: id, }
    });
  },
);