import { createAsyncThunk, nanoid } from '@reduxjs/toolkit';
import { TNetwork, TRoute } from '../modle';
import { invoke } from '@tauri-apps/api';
import { message } from 'antd';

export const callWindowAPI = createAsyncThunk(
  `/callWindowAPI`,
  async (params: void, thunkAPI) => {
    await invoke("call_window_api");
  },
);

export const callScreenShot = createAsyncThunk(
  `/callScreenShot`,
  async (params: void, thunkAPI) => {
    const arr: Uint8Array = await invoke("call_screen_shot");
    return arr;
  },
);

export const callScreenShotBase64 = createAsyncThunk(
  `/callScreenShotBase64`,
  async (params: void, thunkAPI) => {
    const arr: string = await invoke("call_screen_shot_base64");
    console.log(arr);
    return arr;
  },
);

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
    const routes: TRoute[] = await invoke("get_route");
    routes.sort((n1, n2) => parseInt(n1.interfaceId) - parseInt(n2.interfaceId))

    return routes.map(n => {
      let id = nanoid();
      return { ...n, key: id, id: id, }
    });
  },
);

export const addRoute = createAsyncThunk(
  `/addRoute`,
  async (params: TRoute, thunkAPI) => {
    const isSuccess = await invoke("add_route", { addTable: params });
    if (!isSuccess) {
      message.error("添加路由失败");
      throw new Error("添加路由失败！");
    }
    return params;
  },
);

export const removeRoute = createAsyncThunk(
  `/removeRoute`,
  async (params: TRoute, thunkAPI) => {
    if (params.action !== 1) {
      const isSuccess = await invoke("remove_route", {
        deleteAll: false,
        dest: params.dest,
      });
      if (!isSuccess) {
        message.error("删除路由失败");
        throw new Error("删除路由失败！");
      }
    }
    return params;
  },
);

export const removeAllRoute = createAsyncThunk(
  `/removeAllRoute`,
  async (params: void, thunkAPI) => {
    const isSuccess = await invoke("remove_route", { deleteAll: true, dest: "" });
    if (!isSuccess) {
      message.error("清空路由失败");
      throw new Error("清空路由失败！");
    }
  },
);