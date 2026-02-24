extern crate libc;

use crate::util::{to_hex, to_ip, u32_to_ipv4};
use mouse_rs::{types::keys::Keys, Mouse};
use serde::{de, Deserialize, Serialize};
use windows::Win32::{
    Foundation::{ERROR_SUCCESS, WIN32_ERROR},
    NetworkManagement::IpHelper::*,
    Networking::WinSock::AF_INET,
};

#[derive(Serialize, Deserialize, Debug)]
pub(crate) struct NetWork {
    key: String,
    name: String,
    displayName: String,
    description: String,
    interfaceId: String,
    ipv4: String,
    mask: String,
    ipv6: String,
    gateway: String,
    firstDns: String,
    secondDns: String,
    dhcpv4Addr: String,
    macAddr: String,
}

#[derive(Serialize, Deserialize, Debug)]
pub(crate) struct IpAddressTable {
    interfaceId: String,
    ipv4: String,
    mask: String,
}

#[derive(Serialize, Deserialize, Debug)]
pub(crate) struct IpForwardTable {
    interfaceId: String,
    gateway: String,
}

pub(crate) fn fetch_network() -> Vec<NetWork> {
    unsafe {
        let mut size = 10 * 1024u32;
        let adapteraddresses: *mut IP_ADAPTER_ADDRESSES_LH =
            libc::malloc(size as _) as *mut IP_ADAPTER_ADDRESSES_LH;
        let sizepointer = &mut size as *mut u32;
        let o_adapteraddresses = Some(adapteraddresses);
        let r = GetAdaptersAddresses(
            AF_INET,
            GAA_FLAG_SKIP_UNICAST,
            None,
            o_adapteraddresses,
            sizepointer,
        );
        if WIN32_ERROR(r) == ERROR_SUCCESS {
            let mut adapteraddresses1 = match o_adapteraddresses {
                Some(t) => t,
                None => todo!(),
            };
            let mut result = Vec::new();
            result.push(interface_print(adapteraddresses1));
            while !(*adapteraddresses1).Next.is_null() {
                adapteraddresses1 = (*adapteraddresses1).Next;
                result.push(interface_print(adapteraddresses1));
            }
            let tables = fetch_ip_addr_table();
            for r in &mut result {
                for t in &tables {
                    if (*r).interfaceId == t.interfaceId {
                        (*r).ipv4 = (*t).ipv4.clone();
                        (*r).mask = (*t).mask.clone();
                    }
                }
            }
            let forward_tables = fetch_ip_forward_table();
            for r in &mut result {
                for t in &forward_tables {
                    if (*r).interfaceId == t.interfaceId {
                        (*r).gateway = (*t).gateway.clone();
                    }
                }
            }
            return result;
        }
    }
    let result = Vec::new();
    result
}

fn interface_print(adapteraddresses: *mut IP_ADAPTER_ADDRESSES_LH) -> NetWork {
    let mut network: NetWork = NetWork {
        key: String::from(""),
        name: String::from(""),
        displayName: String::from(""),
        description: String::from(""),
        interfaceId: String::from(""),
        ipv4: String::from(""),
        mask: String::from(""),
        ipv6: String::from(""),
        gateway: String::from(""),
        firstDns: String::from(""),
        secondDns: String::from(""),
        macAddr: String::from(""),
        dhcpv4Addr: String::from(""),
    };
    unsafe {
        let friendly_name = match (*adapteraddresses).FriendlyName.to_string() {
            Ok(r) => r,
            Err(_) => todo!(),
        };
        network.displayName = friendly_name;
        let adapter_name = match (*adapteraddresses).AdapterName.to_string() {
            Ok(r) => r,
            Err(_) => todo!(),
        };
        network.key = adapter_name.clone();
        network.name = adapter_name.clone();
        let description = match (*adapteraddresses).Description.to_string() {
            Ok(r) => r,
            Err(_) => todo!(),
        };
        network.description = description;
        let dns_addr = (*adapteraddresses).FirstDnsServerAddress;
        if !&dns_addr.is_null() {
            let lpSockaddr = *(*dns_addr).Address.lpSockaddr;
            network.firstDns = to_ip(&(lpSockaddr.sa_data[2..6])).join(".");
            let dns_addr = (*dns_addr).Next;
            if !&dns_addr.is_null() {
                let lpSockaddr = *(*dns_addr).Address.lpSockaddr;
                network.secondDns = to_ip(&(lpSockaddr.sa_data[2..6])).join(".");
            }
        }
        let dhcp_addr = (*adapteraddresses).Dhcpv4Server;
        if !&dhcp_addr.lpSockaddr.is_null() {
            let lpSockaddr =  *(*adapteraddresses).Dhcpv4Server.lpSockaddr;
            network.dhcpv4Addr = to_ip(&(lpSockaddr.sa_data[2..6])).join(".");
        }
        let gateway_addr = (*adapteraddresses).FirstGatewayAddress;

        if !gateway_addr.is_null() && !(*gateway_addr).Address.lpSockaddr.is_null() {
            let lpSockaddr =  *((*gateway_addr).Address.lpSockaddr);
            network.gateway =
                to_ip(&(lpSockaddr.sa_data[2..6])).join(".");
        }
        network.interfaceId = (*adapteraddresses).Anonymous1.Anonymous.IfIndex.to_string();
        let phys = (*adapteraddresses).PhysicalAddress;
        network.macAddr = to_hex(&phys[..6]).join("-");
    }
    network
}

fn fetch_ip_addr_table() -> Vec<IpAddressTable> {
    // let mouse = Mouse::new();
    // mouse.move_to(500, 500).expect("Unable to move mouse");
    // mouse.press(&Keys::RIGHT).expect("Unable to press button");
    // mouse.release(&Keys::RIGHT).expect("Unable to release button");
    unsafe {
        let mut size = 10 * 1024u32;
        let ipaddrtable: *mut MIB_IPADDRTABLE = libc::malloc(size as _) as *mut MIB_IPADDRTABLE;
        let sizepointer = &mut size as *mut u32;
        let o_ipaddrtable = Some(ipaddrtable);
        let r = GetIpAddrTable(o_ipaddrtable, sizepointer, false);
        let mut tables = Vec::new();
        if WIN32_ERROR(r) == ERROR_SUCCESS {
            let ipaddrtable1 = match o_ipaddrtable {
                Some(t) => t,
                None => todo!(),
            };

            let ptr = (*ipaddrtable1).table.as_ptr();
            for index in 0..(*ipaddrtable1).dwNumEntries {
                let ptr = &*ptr.offset(index as _);
                let t = IpAddressTable {
                    interfaceId: ptr.dwIndex.to_string(),
                    ipv4: u32_to_ipv4(ptr.dwAddr).join("."),
                    mask: u32_to_ipv4(ptr.dwMask).join("."),
                };
                tables.push(t);
            }
        } else {
            println!("{:?}", WIN32_ERROR(r));
        }
        return tables;
    }
}

fn fetch_ip_forward_table() -> Vec<IpForwardTable> {
    unsafe {
        let mut size = 10 * 1024u32;
        let ipaddrtable: *mut MIB_IPFORWARDTABLE =
            libc::malloc(size as _) as *mut MIB_IPFORWARDTABLE;
        let sizepointer = &mut size as *mut u32;
        let o_ipaddrtable = Some(ipaddrtable);
        let r = GetIpForwardTable(o_ipaddrtable, sizepointer, false);
        let mut tables = Vec::new();
        if WIN32_ERROR(r) == ERROR_SUCCESS {
            let ipaddrtable1 = match o_ipaddrtable {
                Some(t) => t,
                None => todo!(),
            };

            let ptr = (*ipaddrtable1).table.as_ptr();
            for index in 0..(*ipaddrtable1).dwNumEntries {
                let ptr = &*ptr.offset(index as _);
                if ptr.dwForwardDest == 0 {
                    let t = IpForwardTable {
                        interfaceId: ptr.dwForwardIfIndex.to_string(),
                        gateway: u32_to_ipv4(ptr.dwForwardNextHop).join("."),
                    };
                    tables.push(t);
                }
            }
        } else {
            println!("{:?}", WIN32_ERROR(r));
        }
        return tables;
    }
}
