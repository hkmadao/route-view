export interface TNetwork {
    key: string;
    name: string;
    displayName?: string;
    description?: string;
    interfaceId: string;
    ipv4: string;
    mask: string;
    ipv6: string;
    gateway: string;
    firstDns: string;
    secondDns: string;
    macAddr: string;
    dhcpv4Addr?: string;
}

export const actionUnChang = 0;
export const actionNew = 1;


export interface TRoute {
    key: string;
    id: string;
    dest: string;
    mask: string;
    nextHop: string;
    interfaceId: string;
    proto: String;
    action?: 0 | 1;
}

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