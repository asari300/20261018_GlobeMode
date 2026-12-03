defmodule PhoenixFmtWeb.PageController do
  use PhoenixFmtWeb, :controller

  def index(conn, _params) do
    conn
    |> put_resp_content_type("text/html", "utf-8")
    |> send_file(200, Application.app_dir(:phoenix_fmt, "priv/index.html"))
  end

  # S400: 利用条件を確かめていない公式ロゴ（mise run logos:fetch が data/logos/ に置く。コミットも配布もしない）。無ければ 404 で、画面は自作のアイコンのまま
  def logo(conn, _params) do
    dir = System.get_env("GLOBE_LOGOS_DIR") || Path.expand("../../../../../../data/logos", __DIR__)

    case File.read(Path.join(dir, "phoenix.svg")) do
      {:ok, svg} ->
        conn
        |> put_resp_header("x-content-type-options", "nosniff")
        |> put_resp_header("content-security-policy", "default-src 'none'; sandbox")
        |> put_resp_content_type("image/svg+xml")
        |> send_resp(200, svg)

      {:error, _} ->
        send_resp(conn, 404, "")
    end
  end

  def healthz(conn, _params), do: json(conn, %{ok: true})
end
