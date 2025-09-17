import { Button, Table } from "antd";
import { ColumnType } from "antd/es/table";
import React, { useEffect, useState } from "react";
import { TNetwork } from "../modle";
import { useInterfaceData } from "../hooks";
import { getNetwork } from "../store/async-thunk";
import { useDispatch } from "react-redux";

function Network() {
  const dataSource = useInterfaceData();
  const dispatch = useDispatch();

  useEffect(() => {
    handleRefresh();
  }, []);

  const handleRefresh = async () => {
    dispatch(getNetwork());
  };

  const columns: ColumnType<TNetwork>[] = [
    {
      width: 50,
      title: "接口",
      dataIndex: "interfaceId",
      key: "interfaceId",
    },
    {
      width: 200,
      title: "显示名称",
      dataIndex: "displayName",
      key: "displayName",
    },
    {
      width: 200,
      title: "Mac地址",
      key: "macAddr",
      dataIndex: "macAddr",
    },
    {
      width: 150,
      title: "IP",
      dataIndex: "ipv4",
      key: "ipv4",
    },
    {
      width: 150,
      title: "掩码",
      key: "mask",
      dataIndex: "mask",
    },
    {
      width: 150,
      title: "默认网关",
      key: "gateway",
      dataIndex: "gateway",
    },
    {
      width: 150,
      title: "DNS1",
      key: "firstDns",
      dataIndex: "firstDns",
    },
    {
      width: 150,
      title: "DNS2",
      key: "secondDns",
      dataIndex: "secondDns",
    },
    {
      width: 300,
      title: "描述",
      dataIndex: "description",
      key: "description",
    },
  ];

  return (
    <>
      <div
        style={{
          display: "flex",
          justifyContent: "end",
        }}
      >
        <Button onClick={handleRefresh}>刷新</Button>
      </div>
      <Table
        size={"small"}
        scroll={{
          x: 300,
          y: 300,
        }}
        columns={columns}
        dataSource={dataSource}
        pagination={false}
      />
    </>
  );
}

export default Network;
