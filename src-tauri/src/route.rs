extern crate libc;

use crate::util::{ipv4_to_u32, u32_to_ipv4};
use serde::{de, Deserialize, Serialize};
use windows::Win32::{
    Foundation::{ERROR_SUCCESS, WIN32_ERROR},
    NetworkManagement::IpHelper::*,
    Networking::WinSock::{AF_INET, MIB_IPPROTO_NETMGMT, NL_ROUTE_PROTOCOL},
};

#[derive(Serialize, Deserialize, Debug)]
pub(crate) struct IpStaticForwardTable {
    interfaceId: String,
    nextHop: String,
    dest: String,
    mask: String,
    /**静态路由为： MIB_IPPROTO_NETMGMT 3*/
    proto: String,
}

pub(crate) fn fetch_ip_manual_forward_table() -> Vec<IpStaticForwardTable> {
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
                println!("{:?}", u32_to_ip(ptr.dwForwardDest));
                // if ptr.Anonymous2.ForwardProto == MIB_IPPROTO_NETMGMT {
                println!(
                    "file: {} lines: {} modulepath: {} function: {}",
                    file!(),
                    line!(),
                    module_path!(),
                    std::any::type_name_of_val(&fetch_ip_manual_forward_table)
                );
                println!("{} {} {:?}", file!(), line!(), ptr.dwForwardAge);
                let t = IpStaticForwardTable {
                    interfaceId: ptr.dwForwardIfIndex.to_string(),
                    nextHop: u32_to_ipv4(ptr.dwForwardNextHop).join("."),
                    dest: u32_to_ipv4(ptr.dwForwardDest).join("."),
                    mask: u32_to_ipv4(ptr.dwForwardMask).join("."),
                    proto: ptr.Anonymous2.ForwardProto.0.to_string(),
                };
                tables.push(t);
                // }
            }
        } else {
            println!("{} {} {:?}", file!(), line!(), WIN32_ERROR(r));
        }
        return tables;
    }
}

fn u32_to_ip(number_ip: u32) -> String {
    let ip_first = number_ip >> 24;
    let ip_second = (number_ip >> 16) & 0xFF;
    let ip_third = (number_ip >> 8) & 0xFF;
    let ip_fourth = number_ip & 0xFF;

    return format!("{0}.{1}.{2}.{3}", ip_first, ip_second, ip_third, ip_fourth);
}

pub(crate) fn delete_route(delete_all: bool, dest: String) -> bool {
    unsafe {
        let mut size = 10 * 1024u32;
        let ipaddrtable: *mut MIB_IPFORWARDTABLE =
            libc::malloc(size as _) as *mut MIB_IPFORWARDTABLE;
        let sizepointer = &mut size as *mut u32;
        let o_ipaddrtable = Some(ipaddrtable);
        let r = GetIpForwardTable(o_ipaddrtable, sizepointer, false);
        if WIN32_ERROR(r) == ERROR_SUCCESS {
            let ipaddrtable1 = match o_ipaddrtable {
                Some(t) => t,
                None => todo!(),
            };

            let ptr = (*ipaddrtable1).table.as_ptr();
            for index in 0..(*ipaddrtable1).dwNumEntries {
                let ptr = &*ptr.offset(index as _);
                if ptr.Anonymous2.ForwardProto == MIB_IPPROTO_NETMGMT {
                    if delete_all {
                        let delete_result = DeleteIpForwardEntry(ptr);
                        if WIN32_ERROR(delete_result) != ERROR_SUCCESS {
                            println!("{:?}", WIN32_ERROR(delete_result));
                            return false;
                        }
                    } else {
                        let ip = ipv4_to_u32(dest.clone());
                        if ptr.dwForwardDest == ip {
                            let delete_result = DeleteIpForwardEntry(ptr);
                            if WIN32_ERROR(delete_result) == ERROR_SUCCESS {
                                continue;
                            } else {
                                println!("{:?}", WIN32_ERROR(delete_result));
                                return false;
                            }
                        } else {
                            return false;
                        }
                    }
                }
            }
            return true;
        }
        return false;
    };
}

pub(crate) fn insert_route(add_table: IpStaticForwardTable) -> bool {
    unsafe {
        let size = 10 * 1024u32;
        let ipforward_row: *mut MIB_IPFORWARDROW = libc::malloc(size as _) as *mut MIB_IPFORWARDROW;
        (*ipforward_row).dwForwardDest = ipv4_to_u32(add_table.dest);
        (*ipforward_row).dwForwardMask = ipv4_to_u32(add_table.mask);
        (*ipforward_row).dwForwardNextHop = ipv4_to_u32(add_table.nextHop);
        (*ipforward_row).dwForwardIfIndex = add_table.interfaceId.parse().unwrap();
        let proto: u32 = add_table.proto.parse().unwrap();
        (*ipforward_row).Anonymous2.dwForwardProto = proto.clone();
        (*ipforward_row).Anonymous2.ForwardProto = NL_ROUTE_PROTOCOL(proto.clone() as i32);
        let r = CreateIpForwardEntry(ipforward_row);
        if WIN32_ERROR(r) == ERROR_SUCCESS {
            return true;
        } else {
            println!("{:?}", WIN32_ERROR(r));
            return false;
        }
    };
}

pub(crate) fn fetch_ip_manual_forward_table2() -> Vec<IpStaticForwardTable> {
    unsafe {
        let size = 10 * 1024u32;
        let mut ipaddrtable: *mut MIB_IPFORWARD_TABLE2 =
            libc::malloc(size as _) as *mut MIB_IPFORWARD_TABLE2;
        let o_ipaddrtable = &mut ipaddrtable as *mut *mut MIB_IPFORWARD_TABLE2;
        //ipv4 route
        let r = GetIpForwardTable2(AF_INET.0 as _, o_ipaddrtable);
        let mut tables = Vec::new();
        match r {
            Ok(_) => {
                let ptr = (*(*o_ipaddrtable)).Table.as_ptr();
                for index in 0..(*(*o_ipaddrtable)).NumEntries {
                    let ptr = &*ptr.offset(index as _);
                    if ptr.Protocol == MIB_IPPROTO_NETMGMT {
                        let mut mask = 0u32;
                        if ptr.DestinationPrefix.PrefixLength != 0 {
                            mask = u32::MAX >> (32 - ptr.DestinationPrefix.PrefixLength);
                        }
                        let t = IpStaticForwardTable {
                            interfaceId: ptr.InterfaceIndex.to_string(),
                            nextHop: u32_to_ipv4(ptr.NextHop.Ipv4.sin_addr.S_un.S_addr).join("."),
                            dest: u32_to_ipv4(
                                ptr.DestinationPrefix.Prefix.Ipv4.sin_addr.S_un.S_addr,
                            )
                            .join("."),
                            mask: u32_to_ipv4(mask).join("."),
                            proto: ptr.Protocol.0.to_string(),
                        };
                        tables.push(t);
                    }
                }
            }
            Err(err) => {
                println!("{:?}", err);
            }
        };
        return tables;
    }
}
