import { useSelector } from 'react-redux';
import { TDomainStore } from '../store/models';
import { componentName } from '../conf';

const selectStatus = (state: { [x: string]: TDomainStore }) => {
  return state[componentName].status;
};

const selectRouteDataData = (state: { [x: string]: TDomainStore }) => {
  return state[componentName].routeData;
};

const selectInterfaceData = (state: { [x: string]: TDomainStore }) => {
  return state[componentName].interfaceData;
};

const selectPngArray = (state: { [x: string]: TDomainStore }) => {
  return state[componentName].pngArray;
};

const selectPngData = (state: { [x: string]: TDomainStore }) => {
  console.log(state[componentName].pngData);
  return state[componentName].pngData;
};

export const useLoadingStatus = () => {
  return useSelector(selectStatus);
};

export const useInterfaceData = () => {
  return useSelector(selectInterfaceData);
};

export const useRouteData = () => {
  return useSelector(selectRouteDataData);
};

export const usePngArray = () => {
  return useSelector(selectPngArray);
};

export const usePngData = () => {
  return useSelector(selectPngData);
};

