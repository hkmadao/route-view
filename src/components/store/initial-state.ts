import { TNetwork, TRoute } from '../modle';
import { TDomainStore } from './models';

export const initNetworkData: TNetwork[] = [
  {
    key: '1',
    name: 'Wlan',
    interfaceId: '1',
    ipv4: '192.168.0.10',
    mask: '255.255.255.0',
    ipv6: '',
    gateway: '192.168.0.1',
    firstDns: '8.8.8.8',
    secondDns: '114.114.114.114',
    macAddr: 'abcdefec',
  },
  {
    key: '2',
    name: '以太网',
    interfaceId: '1',
    ipv4: '192.168.0.10',
    mask: '255.255.255.0',
    ipv6: '',
    gateway: '192.168.0.1',
    firstDns: '8.8.8.8',
    secondDns: '114.114.114.114',
    macAddr: 'abcdefec',
  },
];

export const initRoutekData: TRoute[] = [
  {
    key: '1',
    id: '1',
    dest: '0.0.0.0',
    mask: '0.0.0.0',
    interfaceId: '1',
    nextHop: '172.17.8.1',
    proto: '3',
  },
  {
    key: '2',
    id: '2',
    dest: '172.0.0.0',
    mask: '255.0.0.0',
    interfaceId: '2',
    nextHop: '172.19.30.1',
    proto: '3',
  },
];

export const initialState: TDomainStore = {
  status: 'idle',
  loadingCount: 0,
  routeData: initRoutekData,
  interfaceData: initNetworkData,
};
