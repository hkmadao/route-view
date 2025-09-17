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

export const useLoadingStatus = () => {
  return useSelector(selectStatus);
};

export const useInterfaceData = () => {
  return useSelector(selectInterfaceData);
};

export const useRouteData = () => {
  return useSelector(selectRouteDataData);
};
