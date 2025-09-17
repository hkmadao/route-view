import {
  createSlice,
  createAsyncThunk,
  PayloadAction,
  configureStore,
} from '@reduxjs/toolkit';
import { initialState } from './initial-state';
import { componentName } from '../conf';
import { getNetwork, getRoute } from './async-thunk';

export const slice = createSlice({
  name: componentName,
  initialState,
  reducers: { 
  },
  extraReducers: (builder) => {
    builder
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