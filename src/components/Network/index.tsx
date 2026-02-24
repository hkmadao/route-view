import { Button, Input, Table } from "antd";
import { ColumnType } from "antd/es/table";
import React, { useEffect, useMemo, useState } from "react";
import { TNetwork } from "../modle";
import { useInterfaceData, usePngArray, usePngData } from "../hooks";
import {
  getNetwork,
  callWindowAPI,
  callScreenShot,
  callScreenShotBase64,
} from "../store/async-thunk";
import { useDispatch } from "react-redux";

function Network() {
  const dataSource = useInterfaceData();
  const pngArr = usePngArray();
  const pngBase64 = usePngData();
  const dispatch = useDispatch();

  const url = useMemo(() => {
    if (!pngArr) return;
    // 创建一个Uint8Array（或其他TypedArray类型）
    let uint8 = new Uint8Array(pngArr);
    console.log("uint8", uint8);

    // 使用Uint8Array的buffer属性来获取ArrayBuffer
    let arrayBuffer = uint8.buffer;
    // 将ArrayBuffer转换为Blob
    const blob = new Blob([arrayBuffer], { type: "image/png" });
    // 使用Blob对象，例如创建一个URL用于下载或预览
    const url = URL.createObjectURL(blob);
    console.log("url", url);
    return url;
  }, [pngArr]);

  useEffect(() => {
    handleRefresh();
  }, []);

  const handleRefresh = async () => {
    dispatch(getNetwork());
  };

  const handleScreenShot = async () => {
    // dispatch(callScreenShot());
    dispatch(callScreenShotBase64());
  };

  const handleClick = async () => {
    dispatch(callWindowAPI());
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
        <Input onClick={handleClick} />
        <Button onClick={handleScreenShot}>截图</Button>
        <Button onClick={handleRefresh}>刷新</Button>
      </div>
      <div>
        图片：
        <img src={url} />
      </div>
      <div>
        图片1：
        <img src={`${pngBase64}`} />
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
