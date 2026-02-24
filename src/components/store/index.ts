import {
  createSlice,
  createAsyncThunk,
  PayloadAction,
  configureStore,
} from '@reduxjs/toolkit';
import { initialState } from './initial-state';
import { componentName } from '../conf';
import { addRoute, callScreenShot, callScreenShotBase64, callWindowAPI, getNetwork, getRoute, removeAllRoute, removeRoute } from './async-thunk';
import * as reducers from './actions'

export const slice = createSlice({
  name: componentName,
  initialState,
  reducers: {
    ...reducers,
  },
  extraReducers: (builder) => {
    builder
      .addCase(callWindowAPI.pending, (state, action) => {
      })
      .addCase(callWindowAPI.rejected, (state, action) => {
      })
      .addCase(callWindowAPI.fulfilled, (state, action) => {
      })
      .addCase(callScreenShot.pending, (state, action) => {
        state.status = 'loading';
      })
      .addCase(callScreenShot.rejected, (state, action) => {
        state.status = 'failed';
      })
      .addCase(callScreenShot.fulfilled, (state, action) => {
        state.status = 'succeeded';
        state.pngArray = action.payload;
      })
      .addCase(callScreenShotBase64.pending, (state, action) => {
        state.status = 'loading';
      })
      .addCase(callScreenShotBase64.rejected, (state, action) => {
        state.status = 'failed';
      })
      .addCase(callScreenShotBase64.fulfilled, (state, action) => {
        state.status = 'succeeded';
        state.pngData = action.payload;
      })
      .addCase(getNetwork.pending, (state, action) => {
        state.status = 'loading';
      })
      .addCase(getNetwork.rejected, (state, action) => {
        state.status = 'failed';
      })
      .addCase(getNetwork.fulfilled, (state, action) => {
        state.status = 'succeeded';
        state.interfaceData = action.payload;
      })
      .addCase(getRoute.pending, (state, action) => {
        state.status = 'loading';
      })
      .addCase(getRoute.rejected, (state, action) => {
        state.status = 'failed';
      })
      .addCase(getRoute.fulfilled, (state, action) => {
        state.status = 'succeeded';
        state.routeData = action.payload;
      })
      .addCase(addRoute.pending, (state, action) => {
        state.status = 'loading';
      })
      .addCase(addRoute.rejected, (state, action) => {
        state.status = 'failed';
      })
      .addCase(addRoute.fulfilled, (state, action) => {
        state.status = 'succeeded';
        const newRoutes = state.routeData.filter(item => item.id !== action.payload.id);
        newRoutes.push({ ...action.payload, action: undefined })
        state.routeData = newRoutes;
      })
      .addCase(removeRoute.pending, (state, action) => {
        state.status = 'loading';
      })
      .addCase(removeRoute.rejected, (state, action) => {
        state.status = 'failed';
      })
      .addCase(removeRoute.fulfilled, (state, action) => {
        state.status = 'succeeded';
        state.routeData = state.routeData.filter(item => item.id !== action.payload.id);
      })
      .addCase(removeAllRoute.pending, (state, action) => {
        state.status = 'loading';
      })
      .addCase(removeAllRoute.rejected, (state, action) => {
        state.status = 'failed';
      })
      .addCase(removeAllRoute.fulfilled, (state, action) => {
        state.status = 'succeeded';
        state.routeData = [];
      })
  },
});

export const actions = slice.actions;

const reducer: any = {};
reducer[slice.name] = slice.reducer;

export default configureStore({
  reducer: {
    ...reducer,
  },
});