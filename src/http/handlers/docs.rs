use laravel::prelude::*;
use serde_json::{Value, json};

use crate::support::scalar::{self, Layout, ScalarConfig, Theme};

pub async fn show() -> laravel::Result<Response> {
    let config = ScalarConfig {
        title: Some("Todo API".to_owned()),
        spec_url: Some("/openapi.json".to_owned()),
        theme: Theme::Fastify,
        layout: Layout::Classic,
        ..Default::default()
    };

    scalar::response(&config)
}

pub async fn openapi() -> Response {
    Json(openapi_spec()).with_header("x-content-type-options", "nosniff")
}

fn openapi_spec() -> Value {
    let todo_id_param = json!({
        "name": "todo",
        "in": "path",
        "required": true,
        "description": "Todo identifier",
        "schema": { "type": "integer", "format": "int64", "minimum": 1 },
        "example": 1
    });

    let not_found_response = json!({
        "description": "Todo not found",
        "content": {
            "application/json": {
                "schema": { "$ref": "#/components/schemas/ErrorResponse" }
            }
        }
    });

    let validation_error_response = json!({
        "description": "Validation failed",
        "content": {
            "application/json": {
                "schema": { "$ref": "#/components/schemas/ValidationErrorResponse" }
            }
        }
    });

    let todo_ok_response = |description: &str| {
        json!({
            "description": description,
            "content": {
                "application/json": {
                    "schema": { "$ref": "#/components/schemas/Todo" }
                }
            }
        })
    };

    json!({
        "openapi": "3.1.0",
        "info": {
            "title": "Todo API",
            "version": "1.0.0",
            "description": "Simple API for managing todo items."
        },
        "paths": {
            "/todos": {
                "get": {
                    "summary": "List all todos",
                    "description": "Returns all todo items in the database, with optional filtering by completion status and priority.",
                    "operationId": "listTodos",
                    "tags": ["Todos"],
                    "parameters": [
                        {
                            "name": "done",
                            "in": "query",
                            "required": false,
                            "description": "Filter by completion status",
                            "schema": { "type": "boolean" }
                        },
                        {
                            "name": "priority",
                            "in": "query",
                            "required": false,
                            "description": "Filter by task priority",
                            "schema": { "$ref": "#/components/schemas/Priority" }
                        }
                    ],
                    "responses": {
                        "200": {
                            "description": "List of todos",
                            "content": {
                                "application/json": {
                                    "schema": {
                                        "type": "array",
                                        "items": { "$ref": "#/components/schemas/Todo" }
                                    }
                                }
                            }
                        }
                    }
                },
                "post": {
                    "summary": "Create a new todo",
                    "description": "Validates the input payload and creates a new todo item.",
                    "operationId": "createTodo",
                    "tags": ["Todos"],
                    "requestBody": {
                        "required": true,
                        "content": {
                            "application/json": {
                                "schema": { "$ref": "#/components/schemas/StoreTodo" }
                            }
                        }
                    },
                    "responses": {
                        "201": todo_ok_response("Todo created"),
                        "422": validation_error_response
                    }
                }
            },
            "/todos/{todo}": {
                "get": {
                    "summary": "Get todo by ID",
                    "description": "Retrieves a single todo item by its unique identifier.",
                    "operationId": "showTodo",
                    "tags": ["Todos"],
                    "parameters": [todo_id_param],
                    "responses": {
                        "200": todo_ok_response("Todo found"),
                        "404": not_found_response
                    }
                },
                "put": {
                    "summary": "Replace a todo",
                    "description": "Validates the full payload and replaces an existing todo item.",
                    "operationId": "updateTodo",
                    "tags": ["Todos"],
                    "parameters": [todo_id_param],
                    "requestBody": {
                        "required": true,
                        "content": {
                            "application/json": {
                                "schema": { "$ref": "#/components/schemas/UpdateTodo" }
                            }
                        }
                    },
                    "responses": {
                        "200": todo_ok_response("Todo updated"),
                        "404": not_found_response,
                        "422": validation_error_response
                    }
                },
                "patch": {
                    "summary": "Partially update a todo",
                    "description": "Updates only the provided fields of an existing todo item.",
                    "operationId": "patchTodo",
                    "tags": ["Todos"],
                    "parameters": [todo_id_param],
                    "requestBody": {
                        "required": true,
                        "content": {
                            "application/json": {
                                "schema": { "$ref": "#/components/schemas/PatchTodo" }
                            }
                        }
                    },
                    "responses": {
                        "200": todo_ok_response("Todo updated"),
                        "404": not_found_response,
                        "422": validation_error_response
                    }
                },
                "delete": {
                    "summary": "Delete a todo",
                    "description": "Deletes an existing todo item by its unique identifier.",
                    "operationId": "destroyTodo",
                    "tags": ["Todos"],
                    "parameters": [todo_id_param],
                    "responses": {
                        "204": { "description": "Todo deleted" },
                        "404": not_found_response
                    }
                }
            },
            "/api/version": {
                "get": {
                    "summary": "Framework version",
                    "description": "Returns the installed Laravel for Rust framework version.",
                    "operationId": "apiVersion",
                    "tags": ["System"],
                    "responses": {
                        "200": {
                            "description": "Framework version payload",
                            "content": {
                                "application/json": {
                                    "schema": {
                                        "type": "object",
                                        "required": ["laravel"],
                                        "properties": {
                                            "laravel": { "type": "string", "example": laravel::VERSION }
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            },
            "/up": {
                "get": {
                    "summary": "Health check",
                    "description": "Returns 200 OK when the application is healthy.",
                    "operationId": "healthCheck",
                    "tags": ["System"],
                    "responses": {
                        "200": { "description": "Application is healthy" }
                    }
                }
            }
        },
        "components": {
            "schemas": {
                "Priority": {
                    "type": "string",
                    "enum": ["low", "normal", "high"],
                    "default": "normal",
                    "example": "normal"
                },
                "Todo": {
                    "type": "object",
                    "required": ["id", "title", "priority", "done", "created_at", "updated_at"],
                    "properties": {
                        "id": { "type": "integer", "format": "int64", "example": 1 },
                        "title": { "type": "string", "example": "Review pull requests" },
                        "priority": { "$ref": "#/components/schemas/Priority" },
                        "done": { "type": "boolean", "example": false },
                        "created_at": { "type": "string", "format": "date-time" },
                        "updated_at": { "type": "string", "format": "date-time" }
                    }
                },
                "StoreTodo": {
                    "type": "object",
                    "required": ["title"],
                    "properties": {
                        "title": {
                            "type": "string",
                            "minLength": 3,
                            "maxLength": 255,
                            "example": "Review pull requests"
                        },
                        "priority": { "$ref": "#/components/schemas/Priority" }
                    }
                },
                "UpdateTodo": {
                    "type": "object",
                    "required": ["title", "priority", "done"],
                    "properties": {
                        "title": {
                            "type": "string",
                            "minLength": 3,
                            "maxLength": 255,
                            "example": "Review pull requests"
                        },
                        "priority": { "$ref": "#/components/schemas/Priority" },
                        "done": { "type": "boolean", "example": true }
                    }
                },
                "PatchTodo": {
                    "type": "object",
                    "properties": {
                        "title": {
                            "type": "string",
                            "minLength": 3,
                            "maxLength": 255,
                            "example": "Deploy release v2.1"
                        },
                        "priority": { "$ref": "#/components/schemas/Priority" },
                        "done": { "type": "boolean", "example": true }
                    }
                },
                "ErrorResponse": {
                    "type": "object",
                    "required": ["message"],
                    "properties": {
                        "message": { "type": "string" }
                    }
                },
                "ValidationErrorResponse": {
                    "type": "object",
                    "required": ["message", "errors"],
                    "properties": {
                        "message": { "type": "string" },
                        "errors": {
                            "type": "object",
                            "additionalProperties": {
                                "type": "array",
                                "items": { "type": "string" }
                            }
                        }
                    }
                }
            }
        }
    })
}
