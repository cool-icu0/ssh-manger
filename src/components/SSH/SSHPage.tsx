import React, { useState } from "react";
import ConnectionList from "@/components/SSH/ConnectionList";
import { Outlet } from "react-router-dom";

const SSHPage: React.FC = () => {
  return (
    <div className="ssh-page">
      <div className="ssh-sidebar">
        <ConnectionList />
      </div>
      <div className="ssh-main">
        <Outlet />
      </div>
    </div>
  );
};

export default SSHPage;
