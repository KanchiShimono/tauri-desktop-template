import { Link, useMatchRoute } from "@tanstack/react-router";
import { ListTodo, SquareKanban, UsersRound } from "lucide-react";
import { useTranslation } from "react-i18next";

import { ProfileMenu } from "@/components/profile-menu";
import { Separator } from "@/components/ui/separator";
import {
  Sidebar,
  SidebarContent,
  SidebarFooter,
  SidebarGroup,
  SidebarGroupContent,
  SidebarHeader,
  SidebarMenu,
  SidebarMenuButton,
  SidebarMenuItem,
  SidebarRail,
  SidebarTrigger,
  useSidebar,
} from "@/components/ui/sidebar";

const pages = [
  { to: "/", label: "todo", Icon: () => <ListTodo aria-hidden="true" /> },
  { to: "/assignees", label: "assignees", Icon: () => <UsersRound aria-hidden="true" /> },
] as const;

function useCurrentPage() {
  const matchRoute = useMatchRoute();
  return pages.find(({ to }) => matchRoute({ to }) !== false);
}

export function AppSidebar() {
  const { t } = useTranslation();
  const { setOpenMobile } = useSidebar();
  const currentPage = useCurrentPage();

  return (
    <Sidebar
      collapsible="icon"
      mobileTitle={t("navigation")}
      mobileDescription={t("navigationDescription")}
      mobileCloseLabel={t("closeSidebar")}
    >
      <SidebarHeader>
        <SidebarMenu>
          <SidebarMenuItem>
            <SidebarMenuButton render={<div />}>
              <SquareKanban aria-hidden="true" />
              <span>{t("appName")}</span>
            </SidebarMenuButton>
          </SidebarMenuItem>
        </SidebarMenu>
      </SidebarHeader>
      <SidebarContent>
        <SidebarGroup>
          <SidebarGroupContent>
            <SidebarMenu>
              {pages.map(({ to, label, Icon }) => (
                <SidebarMenuItem key={to}>
                  <SidebarMenuButton
                    isActive={currentPage?.to === to}
                    tooltip={t(label)}
                    render={
                      <Link
                        to={to}
                        activeOptions={{ exact: true }}
                        onClick={() => {
                          setOpenMobile(false);
                        }}
                      />
                    }
                  >
                    <Icon />
                    <span>{t(label)}</span>
                  </SidebarMenuButton>
                </SidebarMenuItem>
              ))}
            </SidebarMenu>
          </SidebarGroupContent>
        </SidebarGroup>
      </SidebarContent>
      <SidebarFooter>
        <ProfileMenu />
      </SidebarFooter>
      <SidebarRail aria-label={t("toggleSidebar")} title={t("toggleSidebar")} />
    </Sidebar>
  );
}

export function SidebarPageHeader() {
  const { t } = useTranslation();
  const { isMobile, open, openMobile } = useSidebar();
  const currentPage = useCurrentPage();

  return (
    <header className="flex h-16 shrink-0 items-center transition-[width,height] ease-linear group-has-data-[collapsible=icon]/sidebar-wrapper:h-12">
      <div className="flex items-center gap-2 px-4">
        <SidebarTrigger
          aria-label={t("toggleSidebar")}
          aria-expanded={isMobile ? openMobile : open}
          className="-ml-1"
        />
        <Separator
          orientation="vertical"
          className="mr-2 data-vertical:h-4 data-vertical:self-auto"
        />
        {currentPage && <h1>{t(currentPage.label)}</h1>}
      </div>
    </header>
  );
}
